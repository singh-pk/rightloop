# 0003. Check every effect before it runs and verify it after

## Context

Effects are where agent apps do harm: a wrong send, a double payment, an action an injected instruction asked for.
Checks that return booleans or raise errors cannot tell a fixable draft from a blocked send or a question for a person.
A person approves a draft, and the app or a model then edits it before it goes out.
A send that times out may or may not have gone through.
Pages, emails and tool results can hold instructions aimed at the model, and scanning text misses paraphrased or split ones.

## Decision

- The app decides what each gate holds. Rightloop supplies built-in checks the app can add, and guarantees that the gate runs.
- Every [check](../concepts.md#actions-and-checks) returns one verdict: `pass`, `fix`, `clarify`, `defer`, `queue` or `stop`. A gate runs its checks in order, and the first verdict other than `pass` wins.
- `fix` returns the step to the app with a reason, `clarify` and `queue` create inbox items, `defer` sets a timer, and `stop` ends the step.
- The ledger writes a row before every attempt, and effects that support idempotency keys get one from it.
- An approval records the hash of the effect's content and arguments, and the ledger runs the effect only when the hash matches.
- An effect whose outcome is unknown is settled by its verifier, which reads back the outside system. An effect with no verifier and an unknown outcome goes to the inbox.
- Content from outside the app passes an inbound gate and carries taint into every value derived from it. By default, an effect whose arguments carry taint needs approval, and the app's policy can name pairs of source and effect as safe.

## Consequences

- Rules from different authors compose without knowing about each other, and every blocked step has a reason and the check that gave it.
- Check order matters, so gates are declared as ordered lists.
- What a person approved is what goes out. A change after approval needs a new approval, so fixes run before approval is asked.
- Effects run at most once. Every effect type needs a verifier, or accepts that unknown outcomes reach a person.
- An injection that slips past the scanner still cannot act alone. Apps that act on outside data see more approvals until they declare which flows are safe.

## Alternatives

- **Guardrails in the prompt:** cheap, but a model can ignore them or be talked out of them.
- **Checks that return booleans or raise errors:** simple, but every app then invents its own handling for fixes, questions and waits.
- **Retrying an effect that timed out:** simple, but it can message, post or pay twice.
- **Scanning text for injections, and nothing else:** catches the obvious ones only. Taint still holds when the scanner misses.
