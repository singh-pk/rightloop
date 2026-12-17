# 0002. Keep next pure

## Context

A flow that does I/O inside its decision logic cannot be replayed, tested without mocks, or resumed after a crash.
Graph builders and model-driven loops both mix the two.

## Decision

- The app supplies `next(state, event) -> step`, a pure function.
- Every outside interaction is a [step](../concepts.md#flow) value the executor carries out and reports back as an event.
- Timed work is a job outside `next`, and its results also arrive as events.

## Consequences

- Any run can be replayed from its journal and checked against new code ([0003](0003-make-the-journal-the-only-source-of-truth.md)).
- Waiting for a person for days costs nothing: the subject has no running process.
- Flows that read like scripts are written as small state machines, and the clients offer builders to keep that short.
