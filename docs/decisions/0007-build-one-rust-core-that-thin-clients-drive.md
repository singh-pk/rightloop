# 0007. Build one Rust core that thin clients drive

## Context

Apps are written in Python, TypeScript, Go and other languages.
Porting gates, ledger, pipeline and learning to each language would make them drift apart.
Some apps want a library in their process. Others run many services, use a language with no native client, or want the core on its own host.
Each native client costs build, release and test work on every platform.

## Decision

- The core is Rust. Clients pull activations from it, run the app's [hooks](../concepts.md#flow), and hand back steps and results. The core never calls code in another language, and Rust apps implement the hook traits, which the runtime calls in the same process.
- The core runs `fold` and `next` for one subject one at a time, in journal order, so neither sees a subject's state change under it. Tools and other hooks inside one step can run in parallel.
- Each subject's queue of incoming events is bounded, at 1,000 events by default. When it is full, the call that adds an event returns an error for the app to handle, and no event is dropped.
- Clients hold no logic beyond generated types, builders and hook registration. The builders keep taint labels on values built from labeled ones.
- Every type that crosses a language or process boundary is defined in `spec/rightloop.proto`, and client types and the daemon's API are generated from it.
- The core runs embedded through a client, or as `rightloopd`, a daemon serving gRPC, HTTP and MCP with the same messages.
- The first clients are Python and TypeScript, which bind through their native extension tools, and Go, which binds through cgo to a C ABI that passes protobuf bytes. Other languages use the daemon.

## Consequences

- Every language gets the same behavior, checked by one conformance suite.
- Async runtimes and errors stay on their own side of the boundary.
- A type change is one edit followed by regeneration, and protobuf compatibility checks catch breaking changes.
- An app moves between embedded and daemon without changing its flow, and any language with gRPC can use the daemon.
- The C ABI stays small, because every message is protobuf bytes, and any later binding reuses it.
- Native builds for each platform are part of every client release.
- Every hook call crosses the boundary as protobuf bytes, and through the daemon as a network round trip too. Built-in stages and checks run in the core without crossing.
- A slow hook holds up later events for its subject, while other subjects keep running.

## Alternatives

- **A native port per language:** idiomatic, but gates and ledgers drift apart, and every fix lands once per language.
- **A core that calls into client code:** simpler client APIs, but it mixes async runtimes and error models across the boundary.
- **The daemon only:** one integration path, but every app runs a second process and pays a network hop.
- **Hand-written types per language:** no generation step, but the types drift apart.
