# 0007. Taint untrusted input and require approval when it reaches an effect

## Context

Pages, emails, posts and tool results can hold instructions aimed at the model.
Scanning text catches some of these, and misses paraphrased or split ones.

## Decision

- Content from outside the app passes an inbound gate and carries [taint](../concepts.md#data-and-ranking).
- Every value derived from tainted content carries its taint.
- An effect whose arguments carry taint needs approval unless the app's policy names that source and effect as safe.

## Consequences

- An injection that slips past the scanner still cannot act alone.
- Apps that act on outside data see more approvals until they declare which flows are safe.
