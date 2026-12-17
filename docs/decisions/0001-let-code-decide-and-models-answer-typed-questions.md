# 0001. Let code decide and models answer typed questions

## Context

Apps that let a model pick the next step skip steps, repeat actions and are hard to test or explain.
Most of what these apps decide is ranking, filtering, pacing and policy, which code does reliably and cheaply.
Models are needed for judgment and language: fit, tone, intent, extraction and drafting.

## Decision

- The app's flow is code: a pure function `next(state, event) -> step` with no I/O. Every outside interaction is a [step](../concepts.md#steps) that the runtime carries out and reports back as an event.
- A model is only ever asked a [question](../concepts.md#questions-and-answers), and code checks each answer before it counts. A draft is an answer too: its text and the ids of the facts it cites.
- A question may list `call` tools its answerer can use to look things up. Each lookup is recorded as an event, and its result is outside content and carries taint. Models never run effects or choose the next step.
- The app declares each tool's kind, and a tool that changes anything outside the app is declared as an effect. The test harness and the conformance suite flag a `call` tool that writes.

## Consequences

- Flows are testable with plain unit tests, and any run can be replayed from its [journal](../concepts.md#flow) and checked against new code.
- Waiting for a person for days costs nothing, because the subject has no running process.
- Every decision can say which code and which answers made it.
- App authors write more code than with a prompt-only agent. Flows that read like scripts become small state machines, and the clients offer builders to keep them short.

## Alternatives

- **A model-driven agent loop**, where the model picks tools and steps: flexible, but hard to test, and every safeguard becomes a prompt the model may ignore.
- **Durable workflows**, step-by-step code that an engine replays after a crash: it reads more naturally than a state machine, but replay breaks when the code is not deterministic, changing code while runs are in flight needs careful versioning, and the state is hidden in the call stack. A pure `next` keeps the state explicit, so it can be inspected, tested and learned from.
- **A graph of nodes and edges**: the flow is visible, but nodes do I/O, so runs cannot be replayed or resumed exactly, and logic moves into edge conditions instead of plain code.
- **Models that never call tools**: fully predictable, but every lookup in a chat answer costs a round trip through `next`. `call` tools change nothing outside the app, so allowing them keeps every safeguard.
