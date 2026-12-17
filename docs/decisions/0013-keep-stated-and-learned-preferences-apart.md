# 0013. Keep stated and learned preferences apart

## Context

An app that learns from behavior can drift from what a person said they want.
A person who said "no night shifts" should never get one because they clicked a few.

## Decision

- Every [slot](../concepts.md) records its source: stated, inferred, learned or default.
- Learned values are soft and never override a stated hard constraint.
- A learned value that conflicts with a stated one becomes a question for the person.

## Consequences

- People keep control of their preferences.
- Learning acts on ranking and tie-breaks, and changes to hard rules come from people.
