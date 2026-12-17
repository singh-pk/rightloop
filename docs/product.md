# Product

Rightloop is an open-source library for AI apps that act on outside data. The app's flow is code, models work inside bounded steps, every action is checked before it runs, and the app gets better from its users' corrections.

## Who it is for

- **Builders:** teams writing chat apps, assistants and background agents that read outside data and take actions for people.
- **Languages:** Rust directly, and Python, TypeScript and Go through thin clients ([clients.md](clients.md)).
- **Answerers:** any model provider over an API, the person's own AI app over MCP, or a person ([0004](decisions/0004-make-answerers-pluggable-and-route-questions-in-config.md)).

## The problem

Apps that let a model drive the flow are hard to trust. The model skips steps, invents facts, repeats sends and follows instructions hidden in the data it reads.
Teams rebuild the same safeguards in every app: approval queues, send ledgers, citation checks, injection guards, pacing and feedback loops.
Few of these apps learn from the corrections people make, so the same mistakes return.

## What it does

1. **Runs the app's flow as code.** The app returns the next step from its state, in whatever style it likes, and Rightloop carries it out ([0001](decisions/0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md)).
2. **Keeps models inside bounds.** A model answers a typed question, or picks among listed tools for a set number of turns, and code checks what it returns.
3. **Checks every action.** Effects pass an ordered chain of checks and a ledger before they run. By default, an effect built from outside content waits for a person's approval, so apps on outside data see many approvals until they name which flows are safe ([0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md)).
4. **Keeps people in charge.** One [inbox](concepts.md#people-and-preferences) holds approvals, questions only a person can answer, and handoffs.
5. **Learns from corrections.** Approvals, edits and labels tune thresholds, weights and prompts, behind an eval gate ([0006](decisions/0006-promote-learned-changes-only-through-an-eval-gate.md)).

## How it differs

- **Agent frameworks** let a model, or a graph of nodes that do I/O, drive the flow, and safeguards sit around it. Rightloop keeps the flow in app code and gives models bounded steps ([0001](decisions/0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md)).
- **Durable workflow engines** keep code running across crashes and long waits, and know nothing of models, approvals or taint. Rightloop gets durability from its journal and checks every effect.
- **Guardrail libraries** check what goes into and comes out of a model. Rightloop checks actions, keeps a ledger of them, and validates every answer, whoever gave it.

## What an app writes

A Python app that ranks events and books one, as a sketch of the client's shape:

```python
from rightloop import App, step, verdict

app = App("events")


@app.fold
def fold(state, event):
    if event.kind == "message":
        state.slots.update(event.slots)
    return state


@app.next
def next_step(state, event):
    if missing := state.slots.missing("genre", "date", "budget"):
        return step.ask(missing)
    if event.kind == "picked":
        return step.effect("book", event_id=event.record.id)
    return step.rank("events")


@app.effect_tool("book")
def book(args):
    return tickets.book(args.event_id)


@app.check("still_available")
def still_available(effect):
    if tickets.sold_out(effect.args.event_id):
        return verdict.stop("sold out")
    return verdict.passed()


app.run()
```

Config names the pipeline, the gate's checks in order, and the answerers for each question:

```toml
[pipelines.events]
source = "catalog"
stages = ["filter", "score", "pool", "decide"]

[gates.book]
checks = ["still_available", "pacing"]

[routes.fit]
answerers = ["provider.small", "provider.large", "person"]
```

## Use cases

These shapes guide the design. Each has a fake environment and a golden label set in `examples/`, and an app written in each client language. Together they form the conformance suite.

| Use case | Shape |
| --- | --- |
| Job search agent | Background cycle: find roles, rank them, draft applications and messages, send after checks or approval |
| Social posting assistant | Scheduled runs: watch feeds, pick what to answer, draft in the account's voice, post in allowed windows |
| Health Q&A | Chat: answer from a medical corpus with a citation for every claim, hand red flags to a doctor |
| Events chat | Chat: learn what the person wants, rank events, book and pay after confirmation |
| Support chat | Chat: follow a procedure per intent, act on orders within policy, hand off to an agent |

## What it guarantees

Rightloop guarantees a short list of invariants, such as that no effect runs without its gate, and leaves every other behavior to the app ([0009](decisions/0009-guarantee-the-invariants-and-leave-every-other-choice-to-the-app.md)).

## Not in scope

- Hosting models or serving inference.
- A visual flow builder. The flow is code.
- A chat UI or widget. Apps bring their own front end.
- Retrieval and vector search. Sources plug in, and Rightloop does not index or embed them.
- Browsers, scrapers and other tools. Apps plug them in as tools or MCP servers.
- A managed cloud service. Rightloop runs embedded or as a daemon on the app's own infrastructure ([0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md)).
