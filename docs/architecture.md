# Architecture

How Rightloop's parts fit together. Terms are defined in [concepts.md](concepts.md), and each choice links to its decision.

## Shape

```text
          ┌──────────────── events ─────────────────┐
          ▼                                         │
 journal ──▶ state ──▶ next(state, event) ──▶ step  │
                                               │    │
                           ┌───────────────────┤    │
                           ▼                   ▼    │
                         gate ──── pass ──▶ executor ──▶ result
                           │
              fix · clarify · defer · queue · stop
```

- **The app** owns `next` and its state. `next` has no I/O ([0002](decisions/0002-keep-next-pure.md)).
- **The journal** is the only source of truth ([0003](decisions/0003-make-the-journal-the-only-source-of-truth.md)).
- **The gate** settles every effect and every inbound item ([0004](decisions/0004-settle-every-check-with-one-of-six-verdicts.md)).
- **The executor** runs answerers, pipelines, timers and the ledger around every effect, puts items in the inbox, and writes each result back as an event.
- **The client** receives the app's own tools and checks as activations, runs them in the app's language and hands back their results ([0009](decisions/0009-build-one-rust-core-and-let-thin-clients-drive-the-loop.md)).

## Invariants

These hold however an app is configured:

1. No effect runs without passing its gate and getting a ledger row first ([0004](decisions/0004-settle-every-check-with-one-of-six-verdicts.md), [0006](decisions/0006-verify-unknown-outcomes-and-never-retry-them-blindly.md)).
2. An approval covers only the exact content approved ([0005](decisions/0005-bind-approval-to-the-exact-content.md)).
3. An effect with an unknown outcome is verified before anything else happens to it ([0006](decisions/0006-verify-unknown-outcomes-and-never-retry-them-blindly.md)).
4. Untrusted input is guarded and tainted, and taint in an effect's arguments requires approval ([0007](decisions/0007-taint-untrusted-input-and-require-approval-when-it-reaches-an-effect.md)).
5. A model answer reaches state only after its schema, references and validators pass ([0001](decisions/0001-let-code-decide-and-models-answer-typed-questions.md)).
6. Every answer records its answerer, and every decision records its config version and inputs hash ([0003](decisions/0003-make-the-journal-the-only-source-of-truth.md)).

## Modules

| Module | Does | Decisions |
| --- | --- | --- |
| Core | Types, the journal and the traits every other module implements | [0001](decisions/0001-let-code-decide-and-models-answer-typed-questions.md), [0002](decisions/0002-keep-next-pure.md), [0003](decisions/0003-make-the-journal-the-only-source-of-truth.md) |
| Store | Storage trait, SQLite and Postgres, snapshots and retention | [0003](decisions/0003-make-the-journal-the-only-source-of-truth.md) |
| Slots | Typed slots, standard slots, language detection, asking for missing ones, facts | [0013](decisions/0013-keep-stated-and-learned-preferences-apart.md), [0016](decisions/0016-give-every-subject-standard-slots-the-core-uses.md) |
| Pipeline | Sources, extract, dedupe, filter, score, pool, rerank, decide | [0001](decisions/0001-let-code-decide-and-models-answer-typed-questions.md) |
| Answer | Answerer trait, providers, host, person, judge, cache, routes, budgets, meter | [0008](decisions/0008-make-answerers-pluggable-and-reach-the-host-through-tool-calls.md), [0017](decisions/0017-route-questions-to-answerers-in-versioned-config.md) |
| Gate | Checks, verdicts, built-in checks, taint | [0004](decisions/0004-settle-every-check-with-one-of-six-verdicts.md), [0007](decisions/0007-taint-untrusted-input-and-require-approval-when-it-reaches-an-effect.md) |
| Ledger | Effects, idempotency, verifiers, receipts | [0005](decisions/0005-bind-approval-to-the-exact-content.md), [0006](decisions/0006-verify-unknown-outcomes-and-never-retry-them-blindly.md) |
| Inbox | Approvals, questions, handoffs, resume | [0004](decisions/0004-settle-every-check-with-one-of-six-verdicts.md) |
| Learn | Signals, attribution, learners, eval gate, config versions | [0012](decisions/0012-promote-learned-changes-only-through-an-eval-gate.md) |
| MCP | Serves the inbox and host questions to the person's AI app, and brings in MCP servers as tools and sources | [0008](decisions/0008-make-answerers-pluggable-and-reach-the-host-through-tool-calls.md) |
| Telemetry | OpenTelemetry export, "why" views | [0003](decisions/0003-make-the-journal-the-only-source-of-truth.md) |
| Runtime | The loop, the executor, jobs and timers, and enforcement of the invariants | [0002](decisions/0002-keep-next-pure.md), [0009](decisions/0009-build-one-rust-core-and-let-thin-clients-drive-the-loop.md) |
| Daemon | gRPC, HTTP and MCP over the same core | [0011](decisions/0011-run-embedded-or-as-a-daemon-on-one-protocol.md) |
| FFI | A C ABI over protobuf bytes, for the Go client | [0014](decisions/0014-write-clients-for-python-typescript-and-go-first.md) |

Each module is a crate named `rightloop-<module>`, with a trait and a default implementation, so any part can be configured or replaced. The runtime enforces the invariants whatever implementation is plugged in, so the gate and the ledger can be replaced but never removed. The daemon is `rightloopd`.

Dependencies point down these layers, and a module uses only modules in lower layers:

| Layer | Modules |
| --- | --- |
| 6 | Daemon, FFI |
| 5 | Runtime |
| 4 | Pipeline, Learn, MCP |
| 3 | Gate, Ledger |
| 2 | Store, Slots, Answer, Inbox, Telemetry |
| 1 | Core |

## Boundaries

- **Language:** every type that crosses into a client is defined in `spec/rightloop.proto` ([0010](decisions/0010-define-every-boundary-type-in-one-protobuf-spec.md)).
- **Process:** an app runs the core embedded or talks to `rightloopd`, with the same messages ([0011](decisions/0011-run-embedded-or-as-a-daemon-on-one-protocol.md)).
- **Trust:** content from outside the app passes the inbound gate and carries taint into everything derived from it ([0007](decisions/0007-taint-untrusted-input-and-require-approval-when-it-reaches-an-effect.md)).

## One booking, end to end

1. A person in the events chat writes "something jazzy this Saturday under 50".
2. The client folds the message into state. The event carries its time, so "this Saturday" is read in the person's timezone, and "under 50" in their currency, from the standard slots ([0016](decisions/0016-give-every-subject-standard-slots-the-core-uses.md)). Slots for genre, date and budget are filled as stated values.
3. `next` sees all required slots and returns `rank("events")`.
4. The pipeline fetches the catalog, drops sold-out and out-of-range events with reasons, scores the rest, and asks the `fit` question about the top ten, which its route sends to the configured answerers ([0017](decisions/0017-route-questions-to-answerers-in-versioned-config.md)).
5. Code validates the answer's ids and computes the final scores. `next` returns a reply with five cards, each carrying its decision trace.
6. The person picks one. `next` returns `effect("book", event)`.
7. The gate checks the slots and re-checks availability. The booking's details come from the catalog, so they carry taint, and the gate returns `queue` for the person's confirmation of this exact booking.
8. The person confirms. The ledger records the attempt, the booking runs, and a verifier reads it back.
9. The pick, the four skipped cards and the confirmation become labels for the taste weights.
