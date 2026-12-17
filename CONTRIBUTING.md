# Contributing

## Before you start

- Everyone in the project follows the [code of conduct](CODE_OF_CONDUCT.md).
- Open an issue for anything larger than a small fix, so the design can be agreed first.
- A change to a design choice edits its decision record in [docs/decisions](docs/decisions/README.md) in the same pull request.

## Making a change

1. Run `mise run setup` once.
2. Follow the rules in [AGENTS.md](AGENTS.md).
3. Run `mise run ci` before opening a pull request. The same check runs on the pull request.
4. Every change reaches `main` through a pull request that passes CI, merged as one squashed commit. The rules are in `.github/settings`.

## License

By contributing, you agree that your contribution is licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), as described in [0008](docs/decisions/0008-license-under-mit-or-apache-2-0.md).
