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

- **The app** owns `fold`, which builds its state from events, and `next`, which picks the next step. Neither does I/O ([0001](decisions/0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md)).
- **The journal** is the only source of truth ([0002](decisions/0002-make-the-journal-the-only-source-of-truth.md)).
- **The gate** settles every effect and every inbound item ([0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md)).
- **The executor** runs answerers, pipelines, timers and the ledger around every effect, puts items in the inbox, and writes each result back as an event.
- **The client** receives the app's hooks as activations, runs them in the app's language and hands back their results ([0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md)).

## Modules

| Module | Does | Decisions |
| --- | --- | --- |
| Core | Types, the journal, and the traits for stores, sources, stages, answerers, checks and verifiers | [0001](decisions/0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md), [0002](decisions/0002-make-the-journal-the-only-source-of-truth.md) |
| Store | Storage trait, SQLite and Postgres, snapshots and retention | [0002](decisions/0002-make-the-journal-the-only-source-of-truth.md) |
| Slots | Typed slots, standard slots, language detection, asking for missing ones | [0005](decisions/0005-track-where-each-preference-came-from-and-keep-stated-ones-first-by-default.md) |
| Pipeline | The stage trait, and built-in sources, extract, dedupe, filter, score, pool, rerank and decide stages | [0001](decisions/0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md) |
| Answer | Providers, person, judge, cache, routes, budgets, meter | [0004](decisions/0004-make-answerers-pluggable-and-route-questions-in-config.md) |
| Gate | Checks, verdicts, built-in checks such as pacing and language, taint | [0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md) |
| Ledger | Effects, idempotency, verifiers | [0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md) |
| Inbox | Approvals, questions, handoffs, resume | [0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md) |
| Learn | Signals, labels, learners, eval gate, config versions | [0006](decisions/0006-promote-learned-changes-only-through-an-eval-gate.md) |
| MCP | The host answerer, serves the inbox to the person's AI app, and brings in MCP servers as tools and sources | [0004](decisions/0004-make-answerers-pluggable-and-route-questions-in-config.md) |
| Telemetry | OpenTelemetry export, and views of why each decision was made, built from its trace | [0002](decisions/0002-make-the-journal-the-only-source-of-truth.md) |
| Runtime | The loop, the executor, agent steps, jobs and timers, and enforcement of the guarantees | [0001](decisions/0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md), [0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md) |
| Daemon | gRPC, HTTP and MCP over the same core | [0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md) |
| FFI | A C ABI over protobuf bytes, for the Go client | [0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md) |

Each module is a crate named `rightloop-<module>`. The runtime is fixed. Every other module is a default implementation of traits in Core, which the app can configure or replace, and a replacement gate, ledger or store passes the conformance suite in [0009](decisions/0009-guarantee-the-invariants-and-leave-every-other-choice-to-the-app.md). The daemon is `rightloopd`.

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

- **Language:** every type that crosses into a client is defined in `spec/rightloop.proto` ([0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md)).
- **Process:** an app runs the core embedded or talks to `rightloopd`, with the same messages ([0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md)).
- **Callers:** `rightloopd` accepts only authenticated callers, by mutual TLS or a token the app configures, and each caller is limited to the tenants it is granted.
- **Tenants:** each tenant's subjects, config and keys are kept apart, in its own store or its own schema.
- **Keys:** provider keys live in the core's config, read from the environment or from a secret store the app plugs in. They never reach client code or the journal.
- **Trust:** content from outside the app passes the inbound gate and carries taint into everything derived from it, as a label that crosses into clients with each value ([0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md)).

## One booking, end to end

The choices in this walkthrough, such as when to ask the person and how to score, belong to this app.

1. A person in the events chat writes "something jazzy this Saturday under 50".
2. `fold` adds the message to state. The event carries its time, so "this Saturday" is read in the person's timezone, and "under 50" in their currency, from the standard slots ([0005](decisions/0005-track-where-each-preference-came-from-and-keep-stated-ones-first-by-default.md)). Slots for genre, date and budget are filled as stated values.
3. `next` sees all required slots and returns `rank("events")`.
4. The pipeline fetches the catalog, drops sold-out and out-of-range events with reasons, scores the rest, and asks the `fit` question about the top ten, which its route sends to the configured answerers ([0004](decisions/0004-make-answerers-pluggable-and-route-questions-in-config.md)).
5. Code validates the answer's ids and computes the final scores. `next` returns a reply with five cards, each carrying its decision trace.
6. The person picks one. `next` returns `effect("book", event)`.
7. The gate checks the slots and re-checks availability. The booking's details come from the catalog, so they carry taint, and the gate returns `queue` for the person's confirmation of this exact booking.
8. The person confirms in the app. The gate runs again, finds the approval for this booking's hash and passes. The ledger records the attempt, the booking runs, and a verifier reads it back.
9. The pick, the four skipped cards and the confirmation become labels for the taste weights.
