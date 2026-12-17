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

## What it guarantees

Rightloop guarantees a short list of invariants, such as that no effect runs without its gate, and leaves every other behavior to the app ([0009](decisions/0009-guarantee-the-invariants-and-leave-every-other-choice-to-the-app.md)).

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
    match event.kind:
        case "answer" if event.question == "preferences":
            state.slots.update(event.answer)
        case "ranked":
            state.cards = event.records[:5]
    return state


@app.next
def next_step(state, event):
    match event.kind:
        case "message":
            return step.infer("preferences", text=event.text)
        case "answer" if missing := state.slots.missing("genre", "date", "budget"):
            return step.ask(missing)
        case "answer":
            return step.rank("events")
        case "ranked":
            return step.reply(cards=state.cards)
        case "picked":
            return step.effect("book", event_id=event.record_id)
        case "booked":
            return step.reply(text="Booked.")
    return step.done()


@app.effect_tool("book", verifier=lambda args: tickets.find(args.event_id))
def book(args):
    return tickets.book(args.event_id)


@app.check("still_available")
def still_available(effect):
    if tickets.sold_out(effect.args.event_id):
        return verdict.stop("sold out")
    return verdict.passed()


app.run()
```

Config names the answerers, the answerers for each question, the pipeline, and the gate's checks in order:

```toml
[answerers.small]
adapter = "openai-compatible"
model = "a-small-model"

[answerers.large]
adapter = "openai-compatible"
model = "a-large-model"

[routes.preferences]
answerers = ["small"]

[routes.fit]
answerers = ["small", "large", "person"]

[pipelines.events]
source = "catalog"
stages = ["filter", "score", "pool", "rerank"]
rerank.question = "fit"

[gates.book]
checks = ["still_available"]
```

## One booking, end to end

The same app, following one request. Its choices, such as when to ask the person and how to score, belong to this app.

1. A person writes "something jazzy this Saturday under 50", and `next` returns `infer("preferences")`.
2. The route sends the question to a small model, and code checks the answer against its schema. The event carries its time, so "this Saturday" is read in the person's timezone and "under 50" in their currency ([0005](decisions/0005-track-where-each-preference-came-from-and-keep-stated-ones-first-by-default.md)). `fold` records genre, date and budget as stated values.
3. With no slot missing, `next` returns `rank("events")`.
4. The pipeline fetches the catalog, drops sold-out and out-of-range events with reasons, scores the rest, and asks the `fit` question about the top ten through its route ([0004](decisions/0004-make-answerers-pluggable-and-route-questions-in-config.md)). `next` replies with five cards, each carrying its decision trace.
5. The person picks one, and `next` returns `effect("book")`.
6. The gate runs `still_available`, then the built-in `taint` check. The booking's details come from the catalog, an outside source, so the taint check returns `queue`, and the person confirms this exact booking ([0003](decisions/0003-check-every-effect-before-it-runs-and-verify-it-after.md)).
7. The gate runs again, finds the approval for this booking's hash and passes. The ledger records the attempt, the booking runs, and the verifier reads it back. `next` replies "Booked.", and the next event ends with `done`.
8. With a learner added, the pick, the four skipped cards and the confirmation become labels for the score weights ([0006](decisions/0006-promote-learned-changes-only-through-an-eval-gate.md)).

## Use cases

These shapes guide the design. Each has a fake environment and a golden label set in `examples/`, and an app written in each client language. Together they form the conformance suite.

| Use case | Shape |
| --- | --- |
| Job search agent | Background cycle: find roles, rank them, draft applications and messages, send after checks or approval |
| Social posting assistant | Scheduled runs: watch feeds, pick what to answer, draft in the account's voice, post in allowed windows |
| Health Q&A | Chat: answer from a medical corpus with a citation for every claim, hand red flags to a doctor |
| Events chat | Chat: learn what the person wants, rank events, book and pay after confirmation |
| Support chat | Chat: follow a procedure per intent, act on orders within policy, hand off to an agent |

## Not in scope

- Hosting models or serving inference.
- Adapters for each model provider. One adapter speaks the OpenAI-compatible API, and other providers plug in as custom answerers or through a gateway.
- A visual flow builder. The flow is code.
- A chat UI or widget. Apps bring their own front end.
- Retrieval and vector search. Sources plug in, and Rightloop does not index or embed them.
- Browsers, scrapers and other tools. Apps plug them in as tools or MCP servers.
- A managed cloud service. Rightloop runs embedded or as a daemon on the app's own infrastructure ([0007](decisions/0007-build-one-rust-core-that-thin-clients-drive.md)).
