# Rightloop

An open-source core for AI apps that act on outside data. Code decides, models answer typed questions, every action is checked before it runs, and the app learns from its users' corrections.

Status: design. There is no release, and the only code is the repo tooling in `xtask`. The [docs](docs/product.md) describe the system as designed.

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
| `docs` | [Product](docs/product.md), [concepts](docs/concepts.md), [architecture](docs/architecture.md), [clients](docs/clients.md) and [decisions](docs/decisions/README.md) |
| `xtask` | Repo rules that the linters cannot express |

Engineering rules are in [AGENTS.md](AGENTS.md), and how to contribute is in [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your choice.
