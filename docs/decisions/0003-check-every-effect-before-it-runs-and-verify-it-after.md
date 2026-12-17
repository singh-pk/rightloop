# 0003. Check every effect before it runs and verify it after

## Context

Effects are where agent apps do harm: a wrong send, a double payment, an action an injected instruction asked for.
Checks that return booleans or raise errors cannot tell a fixable draft from a blocked send or a question for a person.
A person approves a draft, and the app or a model then edits it before it goes out.
A model that reads injected instructions can be told to approve its own effect.
A send that times out may or may not have gone through.
Pages, emails and tool results can hold instructions aimed at the model, and scanning text misses paraphrased or split ones.

## Decision

- The app decides what each gate holds. Rightloop supplies built-in checks the app can add, and guarantees that the gate runs.
- Every tool the app declares as an effect has a gate. `reply` steps pass a reply gate, which has no checks by default, and get a ledger row like an effect.
- Every [check](../concepts.md#actions-and-checks) returns one verdict: `pass`, `fix`, `clarify`, `defer`, `queue` or `stop`. A gate runs its checks in order, and the first verdict other than `pass` wins.
- `fix` returns the step to the app with a reason. `clarify` asks the person a question and returns the answer to the app as an event. `queue` asks the person to approve or reject this exact step. `defer` sets a timer. `stop` ends the step, and `next` receives an event with the reason.
- An approval records the person the app authenticated and allows to approve for that subject. A tool call or answer from a model never counts as one. Through MCP, the approval prompt goes to the person, such as an elicitation. The core cannot tell a person from a host that answers prompts by itself, so the app chooses which hosts receive approval prompts.
- An approval records the hash of the effect's content and arguments. When it arrives, the gate runs again on the approved step, and a check that asked for approval passes when an approval for the step's hash is recorded. A rejection reaches `next` as an event with the person's reason.
- The ledger writes a row before every attempt, runs the effect only when its hash matches the approval, and gives an idempotency key to effects that support one.
- An effect whose outcome is unknown is settled by its verifier, which reads back the outside system. With no verifier, it goes to the inbox by default. The effect's settings can give it up instead, which closes its ledger row without a retry and sends `next` an event.
- Content from outside the app passes an inbound gate, which has no checks by default. Rightloop supplies an injection scanner the app can add. Every source is outside content unless the app marks it as trusted.
- Outside content carries taint into every record and model answer derived from it. Taint is a label on the protobuf types, and the client builders keep it on values built from labeled ones. App code clears it only by a declassify with a reason, which the journal records. A value app code builds from raw content without the builders carries no label, so the guarantee covers what the core and the builders make.
- A built-in `taint` check returns `queue` when an effect's arguments carry taint. By default it runs after the app's own checks in every effect gate, and the app can name pairs of source and effect as safe, move the check or remove it.

## Consequences

- Rules from different authors compose without knowing about each other, and every blocked step has a reason and the check that gave it.
- Check order matters, so gates are declared as ordered lists.
- What a person approved is what goes out. A change after approval needs a new approval, so fixes run before approval is asked.
- A model that is talked into approving cannot act, because no answer from a model counts as an approval.
- Effects run at most once. An effect type without a verifier sends unknown outcomes to a person or gives them up.
- An injection that slips past the inbound gate's checks still cannot act alone. Apps that act on outside data see more approvals until they name which pairs are safe.

## Alternatives

- **Guardrails in the prompt:** cheap, but a model can ignore them or be talked out of them.
- **Checks that return booleans or raise errors:** simple, but every app then invents its own handling for fixes, questions and waits.
- **Retrying an effect that timed out:** simple, but it can message, post or pay twice.
- **Always sending unknown outcomes to a person:** safe, but it forces a person into every app.
- **Letting the person's AI app approve on their behalf:** fewer interruptions, but an injected instruction could then approve its own effect.
- **Scanning text for injections, and nothing else:** catches the obvious ones only. Taint still holds when the scanner misses.
