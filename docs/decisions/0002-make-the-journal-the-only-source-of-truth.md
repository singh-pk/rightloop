# 0002. Make the journal the only source of truth

## Context

Apps keep state, approvals, sends and traces in separate tables that drift apart.
Evals, learning and audits all need to know exactly what was known when a decision was made.
Apps hold personal data, and people can ask for it to be deleted.

## Decision

- Each [subject](../concepts.md#flow) has an append-only journal of events. The app has one more journal for config versions, proposals and promotions, or one per tenant when it has tenants.
- State, the ledger, the inbox, decision traces and telemetry are all built from the journals. State is built by the app's `fold` ([0001](0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md)).
- Every result is written to the journal before `fold`, `next` or any view reads it.
- Every append names the sequence number it expects to follow, and the store accepts it only if that number is still the latest. A server takes a lease on a subject before running its work, 30 seconds by default and renewed while it runs, so servers that share a store rarely collide, and an append still fails if they do.
- By default, records fetched from sources are stored under their content hash in the journal that fetched them, and events refer to them by hash. A source can store references instead, for catalogs too large to keep, and gives up exact replay of what it returned.
- The app journal refers to subject events by id and keeps no copies of their contents.
- Event contents the app marks as sensitive are encrypted with an encryption key per subject, or per part of a subject's data that the app names, such as one conversation. Snapshots and cached answers built from them are encrypted with the same key.
- Deleting a subject deletes its journal, its records and its keys. Deleting one part deletes that part's key, which leaves its contents unreadable and the history intact.
- Storage sits behind a trait. SQLite is the default, and Postgres is built in.

## Consequences

- Replay, audit and eval read the same records the app ran on, including what each source returned at the time.
- Views can be rebuilt or added at any time.
- Decisions and labels from deleted subjects leave the replay sets the eval gate uses. Config already promoted from them stays, because it holds weights and rules, not their data.
- A record fetched for many subjects is stored once in each of their journals.
- Retention keeps every event by default. An app that drops old events cannot replay them, or rebuild state from them with a new version of `fold` ([0001](0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md)).

## Alternatives

- **Separate tables for state, approvals, sends and traces:** familiar, but they drift apart, and nothing records what was known at decision time.
- **Storing only the latest state:** smaller, but it loses the history that replay, learning and audits need.
- **Leases alone to keep one server per subject:** simple, but a server that stalls past its lease can still write out of order.
- **One journal for the whole app:** simple global ordering, but one person's data cannot be removed on its own, and every subject contends for one log.
- **One record store shared by every subject:** less storage, but deleting a subject leaves its records behind.
- **Storing references to source data instead of the data:** smaller, but a replay fetches new data, so it does not repeat what the app saw.
