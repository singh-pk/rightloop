# Engineering rules

These rules apply to every change, by people and by agents.
Tools enforce what they can, and the files listed under Enforcement hold every limit. Review covers the rest.

## Working

- One module per task. Finish it, with tests, before starting the next.
- Design before code: write the module's public interface and its tests first, then make them pass.
- Run `mise run ci` before calling a task done. Never skip the git hooks.

## Library, not app

Rightloop is a library. It guarantees the invariants in [0009](docs/decisions/0009-guarantee-the-invariants-and-leave-every-other-choice-to-the-app.md) and leaves every other choice to the app.
Judge every decision and design change from the library's side: a behavior is either a guarantee or a default the app can change, replace or turn off. No flow, model, store or policy is forced on an app.

## Code

- Write the simplest version that works. Add nothing for a future that has not arrived.
- Names say exactly what a module, type or function does. A name that needs a comment is the wrong name.
- One responsibility per module and per function. Dependencies point one way.
- Inside a crate, import public items from the crate root and crate-private items from their own module, so moving an item between files changes no imports.
- No duplication. Extract shared logic once and reuse it.
- Separate logical steps inside a function with a blank line.
- Comments explain why, never what. Most code needs none.
- Handle every error. Library code never panics.

## Tests

- Unit tests go in a `#[cfg(test)] mod tests` at the end of the file they test. Tests of only the public API go in the crate's `tests` folder.
- A test's name is a sentence about one behavior, such as `rejects_an_empty_id` or `read_returns_what_was_appended`.
- A blank line separates a test's setup, its action and its asserts.
- Asserts compare exact values with `assert_eq!`, so a failure shows both sides.
- Test data shared by several modules lives in the crate's `testing` module, and test modules do not redefine it.
- Tests may `unwrap`: a panic is how a test fails.

## Docs

- Each fact lives in exactly one place. Link to it instead of repeating it.
- Each doc covers only its own subject.
- Short, plain and in the present tense.
- Use the terms in [docs/concepts.md](docs/concepts.md) as defined there.
- Decision records follow [docs/decisions/README.md](docs/decisions/README.md).
- Docs link only downward, in the layer order `xtask` holds, and a decision record links only to earlier ones.
- Doc comments are the library's manual. The first line is one sentence on what the item is or does, such as "Returns…" or "Creates…". After a blank line, short paragraphs say what the name and signature cannot: when to use it and what to watch for.
- `# Errors` lists each error as a bullet that says when it happens. `# Examples` shows use that is not obvious.
- A blank line separates documented enum variants and struct fields.
- An error's message says what went wrong, for logs, in lowercase with no full stop so callers can wrap it. Its doc comment says when it happens and what the caller can do.

## Pure content

Code, comments and docs describe what the system is and why it works that way.
They never mention how it was written, who asked for it, what it replaced or what is still to do.
That context belongs in commit messages and issues.

## Enforcement

| Rule | Enforced by |
| --- | --- |
| Formatting | `rustfmt.toml`, `.taplo.toml`, `.rumdl.toml`, `.editorconfig` with `editorconfig-checker` |
| Lints, panics, function size, complexity, nesting, test code only in test modules | `Cargo.toml` lints, `clippy.toml` |
| Docs on every public item, links in docs, examples in docs | `Cargo.toml` lints, `mise.toml` test and audit tasks |
| File size, comment share and style, history and unfinished-work phrases, links and their direction, decision format, tests in the file they test | `xtask` |
| Duplicated code | `.jscpd.json` |
| Coverage floor | `mise.toml` test task |
| Dependency licenses, advisories, sources | `deny.toml` |
| Unused dependencies | `cargo shear` |
| Spelling | `typos` |
| Secrets | `gitleaks` |
| Every rule above, on every pull request | `.github/workflows/ci.yml` |
| Changes reach `main` only by pull request with CI passing, and release tags never move | `.github/settings`, applied by `mise run github` |
| Duplicated facts in prose, names, blank lines, one-way dependencies, what doc comments and error messages say, test names and layout, imports | Review |
