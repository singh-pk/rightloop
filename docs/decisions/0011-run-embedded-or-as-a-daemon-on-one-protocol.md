# 0011. Run embedded or as a daemon on one protocol

## Context

Some apps want a library in their process.
Others run many services, use a language with no native client, or want the core on its own host.

## Decision

- The core runs embedded through a client, or as `rightloopd`, a daemon serving gRPC, HTTP and MCP.
- Both use the same activation and step messages from the spec ([0010](0010-define-every-boundary-type-in-one-protobuf-spec.md)).

## Consequences

- An app can move between embedded and daemon without changing its flow.
- Any language with gRPC can use the daemon.
