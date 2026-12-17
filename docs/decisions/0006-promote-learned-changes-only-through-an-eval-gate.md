# 0006. Promote learned changes only through an eval gate

## Context

Corrections from people are the best data an app has, and changes learned from them can still make it worse.

## Decision

- Learners turn [labels](../concepts.md#learning) into proposals: new thresholds, weights, rules, prompts or routes ([0004](0004-make-answerers-pluggable-and-route-questions-in-config.md)).
- No learner runs until the app adds one. Rightloop supplies built-in learners for thresholds and weights.
- An automatic promotion happens only after a replay of labeled decisions shows it does no worse than the live config on the metrics the app names. By default these are agreement with the labels and cost per decision.
- Promotion is set per app to off, suggest or auto, with suggest as the default.
- Every config is a version in the app journal, and the latest version is live. A version is the config the app supplies with promoted changes on top. Config the app supplies becomes a new version only when it differs from what it last supplied, and its changed keys replace promoted values for those keys only, so a restart or an unrelated change keeps every promotion.
- A change a person makes by hand is a new config version too, and skips the eval gate unless the app requires it. A person promoting a proposal is a change by hand, recorded with who made it.

## Consequences

- Apps improve from use without silent regressions.
- A model change shows its effect on cost and quality on replayed decisions before it goes live.
- An eval of a changed prompt or route asks its questions again, and pays for those calls.
- Every decision can be traced to the config version that made it, and a rollback makes an older version live again as a new version.
- Learning needs enough labels to replay, so suggest is the default.

## Alternatives

- **Learning live from every signal:** fast, but one bad week of feedback can make the app worse with nobody noticing.
- **Tuning by hand only:** safe, but the corrections people make go unused.
