# 0001. Let code decide and models answer typed questions

## Context

Apps that let a model pick the next step skip steps, repeat actions and are hard to test or explain.
Most of what these apps decide is ranking, filtering, pacing and policy, which code does reliably and cheaply.
Models are needed for judgment: fit, tone, intent, extraction and drafting.

## Decision

- The app's flow is code. It returns the next step from its state ([0002](0002-keep-next-pure.md)).
- A model is asked a [question](../concepts.md#questions-and-answers) with a schema, the context it needs, the references it may cite, and validators.
- Code checks each answer and combines answers with its own scores into decisions.

## Consequences

- Flows are testable with plain unit tests and replay.
- Every decision can say which code and which answers made it.
- App authors write more code than with a prompt-only agent, and get control of every step for it.
