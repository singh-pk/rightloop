# 0006. Promote learned changes only through an eval gate

## Context

Corrections from people are the best data an app has, and changes learned from them can still make it worse.

## Decision

- Learners turn [labels](../concepts.md#learning) into proposals: new thresholds, weights, rules, prompts or routes ([0004](0004-make-answerers-pluggable-and-route-questions-in-config.md)).
- A proposal is promoted only after a replay of labeled decisions shows it does no worse than the live config on the metrics the app names. By default these are agreement with the labels and cost per decision.
- Promotion is set per app to off, suggest or auto, with suggest as the default.
- Every config is a version in the app journal, and the latest version is live. Promoted changes are new versions. Config the app supplies becomes a new version only when it differs from the config it last supplied, so a restart does not undo a promotion.
- A change a person makes by hand is a new config version too, and skips the eval gate unless the app requires it.

## Consequences

- Apps improve from use without silent regressions.
- A model change shows its effect on cost and quality on replayed decisions before it goes live.
- Every decision can be traced to the config version that made it, and any version can be rolled back.
- Learning needs enough labels to replay, so suggest is the default.

## Alternatives

- **Learning live from every signal:** fast, but one bad week of feedback can make the app worse with nobody noticing.
- **Tuning by hand only:** safe, but the corrections people make go unused.
