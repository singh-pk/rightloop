# Product

Rightloop is an open-source core for AI apps that act on outside data. Code decides what happens, models answer narrow typed questions, every action is checked before it runs, and the app gets better from its users' corrections.

## Who it is for

- **Builders:** teams writing chat apps, assistants and background agents that read outside data and take actions for people.
- **Languages:** Rust directly, and Python, TypeScript and Go through thin clients ([clients.md](clients.md)).
- **Models:** any provider over an API, the person's own AI app over MCP, or a person ([0004](decisions/0004-make-answerers-pluggable-and-route-questions-in-config.md)).

## The problem

Apps that let a model drive the flow are hard to trust. The model skips steps, invents facts, repeats sends and follows instructions hidden in the data it reads.
Teams rebuild the same safeguards in every app: approval queues, send ledgers, citation checks, injection guards, pacing and feedback loops.
Few of these apps learn from the corrections people make, so the same mistakes return.

## What it does

1. **Runs the app's flow as code.** The app returns the next step from its state, and Rightloop carries it out ([0001](decisions/0001-let-code-decide-and-models-answer-typed-questions.md)).
2. **Asks models narrow questions.** Every model call has a schema, and code checks each answer before it counts.
3. **Checks every action.** Effects pass an ordered chain of checks and a ledger before they run ([0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md)).
4. **Keeps people in charge.** One [inbox](concepts.md#people-and-preferences) holds approvals, questions only a person can answer, and handoffs.
5. **Learns from corrections.** Approvals, edits and labels tune thresholds, weights and prompts, behind an eval gate ([0006](decisions/0006-promote-learned-changes-only-through-an-eval-gate.md)).

## Use cases

These shapes guide the design. Each ships as an example in `examples/` with a fake environment and a golden label set, and together they form the conformance suite.

| Use case | Shape |
| --- | --- |
| Job search agent | Background cycle: find roles, rank them, draft applications and messages, send after checks or approval |
| Social posting assistant | Scheduled runs: watch feeds, pick what to answer, draft in the account's voice, post in allowed windows |
| Health Q&A | Chat: answer from a medical corpus with a citation for every claim, hand red flags to a doctor |
| Events chat | Chat: learn what the person wants, rank events, book and pay after confirmation |
| Support chat | Chat: follow a procedure per intent, act on orders within policy, hand off to an agent |

## What it never does

- Let a model choose the next step.
- Run an effect that has not passed its checks ([invariants](architecture.md#invariants)).
- Retry an effect whose outcome is unknown without checking first ([invariants](architecture.md#invariants)).
- Let an inferred or learned preference override one the person stated ([0005](decisions/0005-keep-what-people-state-above-what-is-inferred-or-learned.md)).

## Not in scope

- Hosting models or serving inference.
- A visual flow builder. The flow is code.
- A chat UI or widget. Apps bring their own front end.
- Retrieval and vector search. Sources plug in, and Rightloop does not index or embed them.
- Browsers, scrapers and other tools. Apps plug them in as tools or MCP servers.
- A managed cloud service. Rightloop runs embedded or as a daemon on the app's own infrastructure ([0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md)).
