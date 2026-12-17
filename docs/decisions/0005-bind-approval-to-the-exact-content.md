# 0005. Bind approval to the exact content

## Context

A person approves a draft, and the app or a model then edits it before sending.
The sent content is not what was approved.

## Decision

- An approval records the hash of the effect's content and arguments.
- The ledger runs an approved effect only when its hash matches.
- Any change after approval needs a new approval.

## Consequences

- People can trust that what they approved is what went out.
- Small automatic fixes after approval go back to the inbox, so fixes run before approval is asked.
