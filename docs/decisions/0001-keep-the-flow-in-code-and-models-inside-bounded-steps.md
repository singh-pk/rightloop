# 0001. Keep the flow in code and models inside bounded steps

## Context

Apps that let a model pick every next step skip steps, repeat actions and are hard to test or explain.
Most of what these apps decide is ranking, filtering, pacing and policy, which code does reliably and cheaply.
Models are needed for judgment and language: fit, tone, intent, extraction and drafting. Some requests are open-ended enough that a model should choose its own lookups.

## Decision

- The app's flow is a pure function `next(state, event) -> step` with no I/O. Every outside interaction is a [step](../concepts.md#steps) that the runtime carries out and reports back as an event.
- The app builds its state with a pure function `fold(state, event) -> state`. The core runs it over each new event and stores a snapshot every 100 events by default, so state is rebuilt from the latest snapshot and the events after it. Each snapshot records the version of `fold` that made it, and a new version rebuilds state from the first event.
- Apps write `next` in any style: a state machine, a builder from their client, or a graph library of their own.
- Models act only inside steps. An `infer` step asks a [question](../concepts.md#questions-and-answers). An `agent` step lets a model pick among the tools the app lists, for the turns and budget the app sets, and then returns control to `next`.
- How much a model decides is the app's choice for each flow.
- Every tool call a model makes is recorded as an event, and its result is outside content and carries taint. An `effect` tool a model picks goes through its gate like any other effect.
- Code checks each answer before it counts. A draft is an answer too: its text and the ids of the facts it cites.
- The app declares each tool's kind, and a tool that changes anything outside the app is declared as an effect. In tests against a fake environment, the harness flags a `call` tool that writes.
- Apps add their own step kinds, carried out by their own hooks.

## Consequences

- Flows are testable with plain unit tests. A replay feeds a run's recorded [journal](../concepts.md#flow) events to new code and reports the first step that differs, and from there the run needs new answers. Agent steps replay from their recorded turns, and evals measure them.
- Waiting for a person for days costs nothing, because the subject has no running process.
- Every decision can say which code and which answers made it.
- Flows written as state machines take more code than a prompt-only agent, and agent steps cover the open-ended parts.

## Alternatives

- **A model-driven loop as the whole app:** flexible, but nothing holds the flow, and every safeguard becomes a prompt the model may ignore. The agent step offers the same loop inside bounds.
- **Durable workflows**, step-by-step code that an engine replays after a crash: it reads more naturally than a state machine, but replay breaks when the code is not deterministic, changing code while runs are in flight needs careful versioning, and the state is hidden in the call stack. A pure `fold` and `next` keep the state explicit, so it can be inspected, tested and learned from.
- **A graph of nodes and edges as the flow model:** the flow is visible, but nodes do I/O, so runs cannot be replayed or resumed exactly. Apps that like graphs can still build `next` from one.
- **Code-only flows with no agent step:** fully predictable, but it forces one style on apps whose requests are open-ended.
