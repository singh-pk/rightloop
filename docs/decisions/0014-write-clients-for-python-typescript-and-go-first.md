# 0014. Write clients for Python, TypeScript and Go first

## Context

Most AI apps are written in Python or TypeScript, and many backend services that act on outside data are written in Go.
Each client costs build, release and test work on every platform.

## Decision

- The first clients are Python, TypeScript and Go ([clients.md](../clients.md)).
- Python and TypeScript bind to the core through their native extension tools.
- Go binds through cgo to a C ABI that passes protobuf bytes ([0010](0010-define-every-boundary-type-in-one-protobuf-spec.md)).
- Other languages use the daemon ([0011](0011-run-embedded-or-as-a-daemon-on-one-protocol.md)).

## Consequences

- Release work covers three native clients.
- The C ABI is small, because every message is protobuf bytes, and any later binding reuses it.
- Go builds that turn cgo off use the daemon instead.
