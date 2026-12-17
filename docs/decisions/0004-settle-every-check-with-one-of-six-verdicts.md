# 0004. Settle every check with one of six verdicts

## Context

Checks in agent apps return booleans or raise errors, so the app cannot tell a fixable draft from a blocked send or a question for a person.

## Decision

- Every check returns one verdict: `pass`, `fix`, `clarify`, `defer`, `queue` or `stop`.
- A [gate](../concepts.md#actions-and-checks) runs its checks in order, and the first verdict other than `pass` wins.
- `fix` returns the step to the app with a reason, `clarify` and `queue` create inbox items, `defer` sets a timer, and `stop` ends the step.

## Consequences

- Rules from different authors compose without knowing about each other.
- Every blocked step has a reason and the check that gave it.
- Check order matters, so gates are declared as ordered lists.
