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
              fix · ask · defer · queue · stop
```

- **The app** owns `next` and its state. `next` has no I/O ([0002](decisions/0002-keep-next-pure.md)).
- **The journal** is the only source of truth ([0003](decisions/0003-make-the-journal-the-only-source-of-truth.md)).
- **The gate** settles every effect and every inbound item ([0004](decisions/0004-settle-every-check-with-one-of-six-verdicts.md)).
- **The executor** runs answerers, pipelines, the inbox, timers and the ledger around every effect, and writes each result back as an event.
- **The client** runs the app's own tools and checks in the app's language and hands back their results ([0009](decisions/0009-build-one-rust-core-and-let-thin-clients-drive-the-loop.md)).

## Invariants

These hold however an app is configured:

1. No effect runs without passing its gate and getting a ledger row first ([0004](decisions/0004-settle-every-check-with-one-of-six-verdicts.md), [0006](decisions/0006-verify-unknown-outcomes-and-never-retry-them-blindly.md)).
2. An approval covers only the exact content approved ([0005](decisions/0005-bind-approval-to-the-exact-content.md)).
3. An effect with an unknown outcome is verified before anything else happens to it ([0006](decisions/0006-verify-unknown-outcomes-and-never-retry-them-blindly.md)).
4. Untrusted input is guarded and tainted, and taint in an effect's arguments requires approval ([0007](decisions/0007-taint-untrusted-input-and-require-approval-when-it-reaches-an-effect.md)).
5. A model answer reaches state only after its schema, references and validators pass ([0001](decisions/0001-let-code-decide-and-models-answer-typed-questions.md)).
6. Every decision and answer records its answerer, config version and inputs hash ([0003](decisions/0003-make-the-journal-the-only-source-of-truth.md)).

## Modules

| Module | Does | Decisions |
| --- | --- | --- |
| Core | Types, journal, the loop, invariants | [0001](decisions/0001-let-code-decide-and-models-answer-typed-questions.md), [0002](decisions/0002-keep-next-pure.md), [0003](decisions/0003-make-the-journal-the-only-source-of-truth.md) |
| Store | Storage trait, SQLite and Postgres | [0003](decisions/0003-make-the-journal-the-only-source-of-truth.md) |
| Slots | Typed slots, asking for missing ones, facts | [0013](decisions/0013-keep-stated-and-learned-preferences-apart.md) |
| Pipeline | Sources, extract, dedupe, filter, score, pool, rerank, decide | [0001](decisions/0001-let-code-decide-and-models-answer-typed-questions.md) |
| Answer | Answerer trait, providers, host, person, judge, cache | [0008](decisions/0008-make-answerers-pluggable-and-reach-the-host-through-tool-calls.md) |
| Gate | Checks, verdicts, built-in checks, taint | [0004](decisions/0004-settle-every-check-with-one-of-six-verdicts.md), [0007](decisions/0007-taint-untrusted-input-and-require-approval-when-it-reaches-an-effect.md) |
| Ledger | Effects, idempotency, verifiers, receipts | [0005](decisions/0005-bind-approval-to-the-exact-content.md), [0006](decisions/0006-verify-unknown-outcomes-and-never-retry-them-blindly.md) |
| Inbox | Approvals, questions, escalations, handoffs, resume | [0004](decisions/0004-settle-every-check-with-one-of-six-verdicts.md) |
| Learn | Signals, attribution, learners, eval gate, config versions | [0012](decisions/0012-promote-learned-changes-only-through-an-eval-gate.md) |
| MCP | MCP surface, code mode, importing MCP servers | [0008](decisions/0008-make-answerers-pluggable-and-reach-the-host-through-tool-calls.md) |
| Telemetry | OpenTelemetry export, "why" views, meter | [0003](decisions/0003-make-the-journal-the-only-source-of-truth.md) |
| Daemon | gRPC, HTTP and MCP over the same core | [0011](decisions/0011-run-embedded-or-as-a-daemon-on-one-protocol.md) |
| FFI | A C ABI over protobuf bytes, for the Go client | [0014](decisions/0014-write-clients-for-python-typescript-and-go-first.md) |

Each module is a crate named `rightloop-<module>`, with a trait and a default implementation, so any part can be used, configured, replaced or skipped. The daemon is `rightloopd`.

## Boundaries

- Every type that crosses a language or process boundary is defined in `spec/rightloop.proto` ([0010](decisions/0010-define-every-boundary-type-in-one-protobuf-spec.md)).
- How clients drive the loop is in [clients.md](clients.md).
- Examples in `examples/`, one per use case in [product.md](product.md#use-cases), each with a fake environment and a golden label set, form the conformance suite.

## One booking, end to end

1. A person in the events chat writes "something jazzy this Saturday under 50".
2. The client folds the message into state. Slots for genre, date and budget are filled as stated values.
3. `next` sees all required slots and returns `rank("events")`.
4. The pipeline fetches the catalog, drops sold-out and out-of-range events with reasons, scores the rest, and asks the model a typed fit question about the top ten.
5. Code validates the answer's ids and computes the final scores. `next` returns a reply with five cards, each carrying its decision trace.
6. The person picks one. `next` returns `effect("book", event)`.
7. The gate checks the slots, re-checks availability, and returns `queue` for the person's confirmation of this exact booking.
8. The person confirms. The ledger records the attempt, the booking runs, and a verifier reads it back.
9. The pick, the four skipped cards and the confirmation become labels for the taste weights.
