# 0002. Make the journal the only source of truth

## Context

Apps keep state, approvals, sends and traces in separate tables that drift apart.
Evals, learning and audits all need to know exactly what was known when a decision was made.
Apps hold personal data, and people can ask for it to be deleted.

## Decision

- Each [subject](../concepts.md#flow) has an append-only journal of events. The app has one more journal for config versions, proposals and promotions.
- State, the ledger, the inbox, decision traces and telemetry are all built from the journals.
- By default, records fetched from sources are stored once under their content hash, and events refer to them by hash. A source can store references instead, for catalogs too large to keep.
- Event contents the app marks as sensitive are encrypted with a key per subject.
- Deleting a subject deletes its journal. Deleting one part of a subject's data deletes the key for that part, which leaves the contents unreadable and the history intact.
- Storage sits behind a trait, with SQLite and Postgres as the defaults.

## Consequences

- Replay, audit and eval read the same records the app ran on, including what each source returned at the time.
- Views can be rebuilt or added at any time.
- Decisions from deleted subjects leave the replay sets the eval gate uses.
- Journals grow without bound, so snapshots and retention rules are part of the store.

## Alternatives

- **Separate tables for state, approvals, sends and traces:** familiar, but they drift apart, and nothing records what was known at decision time.
- **Storing only the latest state:** smaller, but it loses the history that replay, learning and audits need.
- **One journal for the whole app:** simple global ordering, but one person's data cannot be removed on its own, and every subject contends for one log.
- **Storing references to source data instead of the data:** smaller, but a replay fetches new data, so it does not repeat what the app saw.
