# 0008. License under MIT or Apache 2.0

## Context

Rightloop is open source and meant to be embedded in commercial and open apps alike.

## Decision

- All code in the repository is licensed under MIT or Apache 2.0, at the user's choice, as most Rust projects are.
- Contributions are licensed under the same terms.
- Dependencies must use licenses listed in `deny.toml`, which are compatible with both.

## Consequences

- Anyone can use, change and ship Rightloop with the license notice.
- Users who need a patent grant take Apache 2.0, and GPLv2 projects take MIT.
- Changing the license needs the agreement of every contributor.

## Alternatives

- **MIT alone:** the shortest license, but it carries no patent grant, which some company legal reviews require.
- **Apache 2.0 alone:** carries a patent grant, but is incompatible with GPLv2.
- **A copyleft or source-available license:** guards against closed forks and hosted resale, but keeps many companies from embedding the core.
