# 0003. Make the journal the only source of truth

## Context

Apps keep state, approvals, sends and traces in separate tables that drift apart.
Evals, learning and audits all need to know exactly what was known when a decision was made.

## Decision

- Each subject has an append-only journal of events.
- State, the ledger, the inbox, decision traces and telemetry are all built from the journal.
- Storage sits behind a trait, with SQLite and Postgres as the defaults.

## Consequences

- Replay, audit and eval read the same records the app ran on.
- Views can be rebuilt or added at any time.
- Journals grow without bound, so snapshots and retention rules are part of the store.
