# Architecture

How Rightloop's parts fit together. Terms are defined in [concepts.md](concepts.md), and each choice links to its decision record.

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
- **The gate** settles every reply, effect and inbound item ([0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md)).
- **The executor** runs answerers, pipelines, timers and the ledger around every effect, puts items in the inbox, and writes each result back as an event.
- **The client** receives the app's hooks as activations, runs them in the app's language and hands back their results ([0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md)).

## Modules

| Module | Does | Records |
| --- | --- | --- |
| Core | Types, the journal, and the traits for stores, sources, stages, answerers, checks and verifiers | [0001](decisions/0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md), [0002](decisions/0002-make-the-journal-the-only-source-of-truth.md) |
| Store | Storage trait, SQLite and Postgres, snapshots and retention | [0002](decisions/0002-make-the-journal-the-only-source-of-truth.md) |
| Slots | Typed slots, standard slots, language detection, asking for missing ones | [0005](decisions/0005-track-where-each-preference-came-from-and-keep-stated-ones-first-by-default.md) |
| Pipeline | The stage trait, and built-in sources, extract, dedupe, filter, score, pool, rerank and decide stages | [0001](decisions/0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md) |
| Answer | The OpenAI-compatible provider adapter, person, judge, cache, routes, budgets, meter | [0004](decisions/0004-make-answerers-pluggable-and-route-questions-in-config.md) |
| Gate | Checks, verdicts, and built-in checks such as pacing, language and taint | [0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md) |
| Ledger | Effects, idempotency, verifiers | [0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md) |
| Inbox | Approvals, questions, unknown outcomes, handoffs, resume | [0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md) |
| Learn | Signals, labels, learners, eval gate, config versions | [0006](decisions/0006-promote-learned-changes-only-through-an-eval-gate.md) |
| MCP | The host answerer, serves the inbox to the person's AI app, and brings in MCP servers as tools and sources | [0004](decisions/0004-make-answerers-pluggable-and-route-questions-in-config.md) |
| Telemetry | OpenTelemetry export, and views of why each decision was made, built from its trace | [0002](decisions/0002-make-the-journal-the-only-source-of-truth.md) |
| Runtime | The loop, the executor, agent steps, jobs and timers, and enforcement of the guarantees | [0001](decisions/0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md), [0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md) |
| Daemon | gRPC, HTTP and MCP over the same core | [0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md) |
| FFI | A C ABI over protobuf bytes, for the Go client | [0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md) |

Each module is a crate named `rightloop-<module>`. The runtime is fixed. Core, Daemon and FFI are the library itself. Every other module is a default implementation of traits in Core, which the app can configure or replace under [0009](decisions/0009-guarantee-the-invariants-and-leave-every-other-choice-to-the-app.md). The daemon is `rightloopd`.

Dependencies point down these layers, and a module uses only modules in lower layers. Modules in layer 3 never call each other: they read the journal and reach other modules through traits in Core, and the runtime connects them.

| Layer | Modules |
| --- | --- |
| 5 | Daemon, FFI |
| 4 | Runtime |
| 3 | Slots, Pipeline, Answer, Gate, Ledger, Inbox, Learn, MCP, Telemetry |
| 2 | Store |
| 1 | Core |

## Boundaries

- **Language:** every type that crosses into a client is defined in `spec/rightloop.proto` ([0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md)).
- **Process:** an app runs the core embedded or talks to `rightloopd`, with the same messages ([0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md)).
- **Callers:** `rightloopd` accepts only authenticated callers, by mutual TLS or a token the app configures, and each caller is limited to the tenants it is granted.
- **Tenants:** each tenant's subjects, config and provider keys are kept apart, in its own store or its own schema by default.
- **Keys:** keys for the built-in provider adapter live in the core's config, read from the environment or from a secret store the app plugs in. A custom answerer keeps its own keys. No key reaches the journal.
- **Trust:** content from outside the app passes the inbound gate and carries taint ([0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md)).

## Scaling

Subjects are independent, so they run in parallel across workers and servers, and only one subject's own events wait for each other.

```text
 server 1 ──┐                        ┌── append(subject A, expects 41) ✓ becomes 42
 server 2 ──┼── lease, pull work ────┤
 server 3 ──┘          store         └── append(subject A, expects 41) ✗ conflict, retry
```

- **Store:** SQLite suits one server. Servers that share work share a Postgres store, and leases and checked appends keep each subject in order ([0002](decisions/0002-make-the-journal-the-only-source-of-truth.md)).
- **Grain:** a subject is the smallest unit that needs its events in order, such as one conversation, ticket or applicant. A subject as wide as a whole company puts all its work in one line.
- **Costs:** model calls dominate, and answerer limits, budgets and the cache keep them in bounds ([0004](decisions/0004-make-answerers-pluggable-and-route-questions-in-config.md)). Ranking runs over the records a source returns, so large catalogs are narrowed by the source first.
- **Load:** each subject's queue is bounded, and a full queue is an error the app handles ([0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md)).
