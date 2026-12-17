# 0010. Define every boundary type in one protobuf spec

## Context

Clients, the daemon and stored journals all share the same types.
Hand-written types in each language drift apart.

## Decision

- Every type that crosses a language or process boundary is defined in `spec/rightloop.proto`.
- Client types and the daemon's API are generated from it.

## Consequences

- A type change is one edit followed by regeneration.
- Breaking changes are caught by protobuf compatibility checks.
