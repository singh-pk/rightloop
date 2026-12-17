# Decision records

Each file records one decision that shapes Rightloop: what was chosen and why.

## Format

- File name: `NNNN-the-choice-made.md`, numbered in order. A number is never reused.
- Title: `# NNNN. The choice made`.
- Sections, in order: `## Context`, `## Decision`, `## Consequences`, `## Alternatives`.
- A decision records a choice someone could reasonably argue against, and Alternatives says what was rejected and why.
- A decision is made from the library's side, as [AGENTS.md](../../AGENTS.md#library-not-app) requires.
- One decision per file. Link to other decisions instead of restating them.

## Changing a decision

Edit the decision in place so it always states what is true. Git keeps the history, and the commit message gives the reason.
A decision that stops applying is deleted, and its number stays unused.
