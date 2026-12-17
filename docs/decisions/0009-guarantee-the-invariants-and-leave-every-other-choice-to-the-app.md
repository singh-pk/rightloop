# 0009. Guarantee the invariants and leave every other choice to the app

## Context

Rightloop is a library, and the apps built on it differ in their flows, models, stores and policies.
A library that decides policy for its apps gets worked around or dropped.
A library that guarantees nothing gives apps no reason to use it.

## Decision

- Rightloop guarantees these, however an app is configured and whatever it plugs in:
  1. No reply, and no tool declared as an effect, runs without passing its gate and getting a ledger row first ([0003](0003-check-every-effect-before-it-runs-and-verify-it-after.md)).
  2. An approval records the person the app authenticated, no model answer or tool call counts as one, and it covers only the exact content approved ([0003](0003-check-every-effect-before-it-runs-and-verify-it-after.md)).
  3. An effect with an unknown outcome is settled by its verifier, by a person or by giving it up, and is never retried blindly ([0003](0003-check-every-effect-before-it-runs-and-verify-it-after.md)).
  4. Content from outside the app carries taint into every record and model answer derived from it, and into every value the client builders make from those. Only a declassify that the journal records clears it ([0003](0003-check-every-effect-before-it-runs-and-verify-it-after.md)).
  5. A model answer reaches state only after its schema and validators pass ([0001](0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md)).
  6. Every answer records its answerer, and every decision records its config version and inputs hash ([0002](0002-make-the-journal-the-only-source-of-truth.md)).
  7. State is built only by folding the journal's events, and every result is written to the journal before anything reads it ([0002](0002-make-the-journal-the-only-source-of-truth.md)).
  8. A replay of a journal reports the first step that differs from what the journal recorded ([0001](0001-keep-the-flow-in-code-and-models-inside-bounded-steps.md)).
  9. `fold` and `next` run for one subject one at a time, in journal order ([0007](0007-build-one-rust-core-that-thin-clients-drive.md)).
- Every other behavior is a default the app can change, replace or turn off: how its flow is written, how much a model decides, steps, pipeline stages and outcomes, slots, answerers and routes, stores, checks, learning, and when a person is involved.
- The runtime is fixed and enforces the guarantees. Every other module is replaceable, and a replacement passes the conformance suite's tests for the guarantees it touches.
- Each default is documented as a default, together with the setting that changes it.

## Consequences

- Apps with different flows and policies use one library without forking it.
- A new feature ships as a building block or as a default the app can turn off, never as a required workflow.
- The guarantees are short and fixed, so changing one is a breaking change.
- Apps promise that `fold` and `next` are pure and that every tool that changes something outside the app is declared as an effect. The library cannot enforce either, and guarantees 1, 7 and 8 rest on both.

## Alternatives

- **An opinionated framework:** a fast start, but apps that differ fight it or leave it.
- **A toolkit with no guarantees:** the most freedom, but nothing holds across apps, which is the reason to use a shared core.
- **A replaceable runtime too:** the most freedom, but a replacement runtime could skip the gate, and nothing would hold.
- **Guarantees that apps can turn off too:** the most flexible, but an app could then skip its gate, and the guarantees would mean nothing.
