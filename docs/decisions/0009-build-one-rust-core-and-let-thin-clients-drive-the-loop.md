# 0009. Build one Rust core and let thin clients drive the loop

## Context

Apps are written in Python, TypeScript, Go and other languages.
Porting gates, ledger, pipeline and learning to each language would make them drift apart.

## Decision

- The core is Rust.
- Clients pull activations from the core, run the app's code, and hand back steps. The core never calls client code.
- Clients hold no logic beyond types, builders and callback registration ([clients.md](../clients.md)).

## Consequences

- Every language gets the same behavior, checked by one conformance suite.
- Async runtimes and errors stay on their own side of the boundary.
- Native builds for each platform are part of every client release.
