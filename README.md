# Rightloop

An open-source library for AI apps that act on outside data.

Status: design. There is no release. The code is the journal in `crates` and the repo tooling in `xtask`. The [docs](docs/README.md) describe the system as designed.

## Setup

Install [mise](https://mise.jdx.dev), then:

```sh
mise run setup
```

This installs the pinned toolchain and turns on the git hooks.

## Commands

`mise tasks` lists every command with what it does, and [mise.toml](mise.toml) defines them.
The pre-commit hook checks formatting, and CI runs `mise run ci` on every pull request.

## Layout

| Path | Holds |
| --- | --- |
| `crates` | The Rust crates, one per module from [docs/architecture.md](docs/architecture.md#modules) |
| `docs` | The design, listed in reading order in [docs/README.md](docs/README.md) |
| `xtask` | Repo rules that the linters cannot express |

Engineering rules are in [AGENTS.md](AGENTS.md), and how to contribute is in [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your choice.
