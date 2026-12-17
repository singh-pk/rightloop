# Clients

How apps in other languages use the Rust core. The choice of model is in [0009](decisions/0009-build-one-rust-core-and-let-thin-clients-drive-the-loop.md), and the first languages are in [0014](decisions/0014-write-clients-for-python-typescript-and-go-first.md).

## How every client works

- **The client drives the loop.** It pulls the next activation from the core, calls the app's `next`, checks and tools in its own language, and hands back the step.
- **The core never calls client code.** This keeps async runtimes, threads and errors on each side of the boundary apart.
- **Types are generated** from `spec/rightloop.proto` ([0010](decisions/0010-define-every-boundary-type-in-one-protobuf-spec.md)). Hand-written code is limited to idiomatic builders, callback registration and errors.
- **No logic is duplicated.** Gates, ledger, pipeline, inbox and learning run in the core. A client that grows its own copy of any of them is a bug.
- **Every client passes the conformance suite** built from `examples/`.

## Layout

| Path | Holds |
| --- | --- |
| `clients/python` | The Python package `rightloop` |
| `clients/typescript` | The npm package `rightloop` |
| `clients/go` | The Go module `github.com/singh-pk/rightloop/clients/go` |
| `crates/rightloop-ffi` | The C ABI the Go client binds to |
| `clients/<language>/examples` | The use cases from [product.md](product.md) written in that language |

Each client has its own README, its own tests and its own tasks in `mise.toml`, and its tools join `mise.toml` with its code.

## Python

- **Binding:** PyO3, built with maturin.
- **Package:** `rightloop` on PyPI, with wheels for macOS, Linux and Windows on x86-64 and ARM, one per platform built against the stable ABI.
- **Shape:** typed classes for every boundary type, async support through `asyncio`, and Pydantic models accepted wherever a schema is expected.
- **Tools:** uv for environments and builds, ruff for linting and formatting, pytest for tests.

## TypeScript

- **Binding:** napi-rs, with a WASM build for browsers and edge runtimes.
- **Package:** `rightloop` on npm, with one prebuilt native package per platform pulled in as optional dependencies.
- **Shape:** generated types, promises for every asynchronous call, and Zod or JSON Schema accepted wherever a schema is expected.
- **Tools:** pnpm for packages, Biome for linting and formatting, Vitest for tests.

## Go

- **Binding:** cgo against `rightloop-ffi`, a C ABI of a few functions that take and return protobuf bytes.
- **Package:** a Go module at `clients/go`, tagged `clients/go/vX.Y.Z`, so `go get` needs no Rust toolchain.
- **Prebuilt libraries:** the release workflow builds a stripped static library of `rightloop-ffi` for macOS, Linux and Windows on x86-64 and ARM. It adds them to the module in a release commit that only the tag points to, because Go fetches modules from tags. `main` holds no binaries.
- **Shape:** generated structs for every boundary type, `context.Context` on every call that can block, errors as values, and Go structs with JSON Schema tags accepted wherever a schema is expected.
- **Tools:** the Go toolchain for builds and tests, golangci-lint for linting and formatting.
- **Without cgo:** builds with `CGO_ENABLED=0` connect to `rightloopd` through the same API.

## Other languages

Other languages connect to `rightloopd` over gRPC with types generated from the same spec ([0011](decisions/0011-run-embedded-or-as-a-daemon-on-one-protocol.md)). A native binding is added for a language only when the daemon is a real limit for its users.
