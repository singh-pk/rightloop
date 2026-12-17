# Clients

How apps in other languages use the Rust core. The choice of model is in [0009](decisions/0009-build-one-rust-core-and-let-thin-clients-drive-the-loop.md), and the first languages are in [0014](decisions/0014-write-clients-for-python-typescript-and-go-first.md).

## How every client works

- **The client drives the loop** ([0009](decisions/0009-build-one-rust-core-and-let-thin-clients-drive-the-loop.md)). It pulls the next activation from the core, runs the app's code for it in its own language, and hands back the step or the result.
- **Activations for one subject run one at a time, in order.** A client runs workers that pull activations up to a concurrency limit, so different subjects run in parallel and no two events for one subject ever see the same state.
- **Types are generated** from `spec/rightloop.proto` ([0010](decisions/0010-define-every-boundary-type-in-one-protobuf-spec.md)). Hand-written code is limited to idiomatic builders, hook registration and errors.
- **No logic is duplicated.** Slots, language detection, routing, provider calls, gates, the ledger, pipelines, the inbox and learning run in the core. A client that grows its own copy of any of them is a bug.
- **Every client passes the conformance suite** built from `examples/`.

## Hooks

The app registers these in its own language, and each reaches the client as an activation:

| Hook | What the app supplies |
| --- | --- |
| `next` | The flow: the next step from state and event. |
| Tool | A call to the app's own APIs, for `call` and `effect` steps. |
| Check | A rule that returns a verdict, such as "this event is still available". |
| Verifier | A read-back of the app's outside system that settles an unknown outcome. |
| Source | Records from the app's own catalogs and feeds. |
| Answerer | A custom answerer, such as a company's internal model. |

## Versions

- The spec has a versioned package, such as `rightloop.v1`. A breaking change starts a new version.
- Clients release in step with the core, with the same version number.
- `rightloopd` serves every spec version it supports, so apps on an older client keep working against a newer daemon.

## Layout

| Path | Holds |
| --- | --- |
| `crates/rightloop` | The Rust crate `rightloop`, which re-exports the module crates |
| `clients/python` | The Python package `rightloop` |
| `clients/typescript` | The npm package `rightloop` |
| `clients/go` | The Go module `github.com/singh-pk/rightloop/clients/go` |
| `crates/rightloop-ffi` | The C ABI the Go client binds to |
| `clients/<language>/examples` | The use cases written in that language |

Each client has its own README, its own tests and its own tasks in `mise.toml`, and its tools join `mise.toml` with its code.

## Rust

- **Binding:** none. Rust apps depend on the `rightloop` crate and implement the hook traits directly.
- **Shape:** the module crates from [architecture.md](architecture.md#modules), each usable alone.
- **Tests:** Rust apps pass the same conformance suite as every client.

## Python

- **Binding:** PyO3, built with maturin.
- **Package:** `rightloop` on PyPI, with wheels for macOS, Linux and Windows on x86-64 and ARM. One wheel per platform is built against the stable ABI, and free-threaded Python, which the stable ABI does not cover, gets wheels of its own.
- **Shape:** typed classes for every boundary type, async support through `asyncio`, and Pydantic models accepted wherever a schema is expected.
- **Tools:** uv for environments and builds, ruff for linting and formatting, pytest for tests.

## TypeScript

- **Binding:** napi-rs, for Node.js, Bun and Deno.
- **Package:** `rightloop` on npm, with one prebuilt native package per platform pulled in as optional dependencies.
- **Shape:** generated types, promises for every asynchronous call, and Zod or JSON Schema accepted wherever a schema is expected.
- **Tools:** pnpm for packages, Biome for linting and formatting, Vitest for tests.
- **Browsers and edge runtimes:** they call `rightloopd` over HTTP. The core never runs in a browser, where its provider keys would be exposed.

## Go

- **Binding:** cgo against `rightloop-ffi`, a C ABI of a few functions that take and return protobuf bytes.
- **Package:** a Go module at `clients/go`, tagged `clients/go/vX.Y.Z`, so `go get` needs no Rust toolchain.
- **Prebuilt libraries:** the release workflow builds a stripped static library of `rightloop-ffi` for macOS, Linux and Windows on x86-64 and ARM. It adds them to the module in a release commit that only the tag points to, because Go fetches modules from tags. `main` holds no binaries.
- **Shape:** generated structs for every boundary type, `context.Context` on every call that can block, errors as values, and Go structs with JSON Schema tags accepted wherever a schema is expected.
- **Tools:** the Go toolchain for builds and tests, golangci-lint for linting and formatting.
- **Without cgo:** builds with `CGO_ENABLED=0` connect to `rightloopd` through the same API.

## Other languages

Other languages connect to `rightloopd` over gRPC with types generated from the same spec ([0011](decisions/0011-run-embedded-or-as-a-daemon-on-one-protocol.md)). A native binding is added for a language only when the daemon is a real limit for its users.
