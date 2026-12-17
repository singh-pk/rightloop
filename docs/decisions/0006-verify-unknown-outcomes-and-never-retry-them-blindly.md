# 0006. Verify unknown outcomes and never retry them blindly

## Context

A send that times out may or may not have gone through.
Retrying it can message a person twice, post twice or pay twice.

## Decision

- The [ledger](../concepts.md#actions-and-checks) writes a row before every attempt.
- An effect whose outcome is unknown is settled by its verifier, which reads back the outside system.
- An effect with no verifier and an unknown outcome goes to the inbox.
- Effects that support idempotency keys get one from the ledger row.

## Consequences

- Effects run at most once.
- Every effect type needs a verifier or accepts that unknown outcomes reach a person.
