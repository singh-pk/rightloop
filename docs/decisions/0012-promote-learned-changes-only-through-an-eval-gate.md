# 0012. Promote learned changes only through an eval gate

## Context

Corrections from people are the best data an app has, and changes learned from them can still make it worse.

## Decision

- Learners turn [labels](../concepts.md#learning) into proposals: new thresholds, weights, rules or prompts.
- A proposal is promoted only after a replay of labeled decisions shows it does not do worse.
- Promotion is set per app to off, suggest or auto, and every promoted change is a new config version.

## Consequences

- Apps improve from use without silent regressions.
- Every decision can be traced to the config version that made it, and any version can be rolled back.
- Learning needs enough labels to replay, so new apps start in suggest mode.
