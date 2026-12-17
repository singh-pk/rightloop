# 0017. Route questions to answerers in versioned config

## Context

Apps need a cheap model for extraction, a strong one for judgment, the person's own AI when it is connected, and a person when models are unsure.
Naming models in code ties the flow to one setup, and leaves the choice of model untested.

## Decision

- Code names the [question](../concepts.md#questions-and-answers), and a route in config lists the answerers to try in order ([0008](0008-make-answerers-pluggable-and-reach-the-host-through-tool-calls.md)).
- When an answerer fails, times out or would exceed its budget, the next one in the route answers.
- Routes and budgets are set per app, per tenant and per subject, and the narrowest scope wins.
- Providers declare their capabilities: structured output, context size and cost. A route that gives a question an answerer without a capability it needs fails when config loads.
- Budgets cap the cost and time of each question, and the meter counts calls and spend per subject and per app.
- Routes are part of the config version, so a route change is a proposal that passes the eval gate ([0012](0012-promote-learned-changes-only-through-an-eval-gate.md)).

## Consequences

- One app runs on a small model, a large model, the host or a local model without a code change.
- Tenants can bring their own keys and models.
- A model change shows its effect on cost and quality on replayed decisions before it goes live.
