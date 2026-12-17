# 0004. Make answerers pluggable and route questions in config

## Context

Some apps pay for their own model calls, through providers whose APIs differ and change often, some run inside a person's own AI app, and some questions only a person can answer.
Apps need a cheap model for extraction, a strong one for judgment, and a person when models are unsure.
MCP sampling, the protocol's way for a server to ask the host's model, is deprecated in the [2026-07-28 specification](https://modelcontextprotocol.io/specification/2026-07-28/changelog).
Its multi round-trip requests, where a server answers a call with a request and the client calls again with the reply, carry only sampling and elicitation, so they give no other path to the host's model.

## Decision

- An [answerer](../concepts.md#questions-and-answers) trait answers questions. Built-ins are host, person, judge, cache, and one provider adapter for the OpenAI-compatible API, which most providers, local model servers and gateways accept. Other providers plug in as custom answerers, or through a gateway. Every answer is validated the same way, whoever gave it.
- The host answerer returns the question as a tool result with its schema, and the host's next tool call carries the answer.
- Code names the question, and a route in config lists the answerers to try in order. When one fails, times out or would exceed its budget, the next one answers. When every answerer fails, `next` receives an event with each one's reason. A validator can reject an answer whose confidence is below a floor the app sets, which counts as a failure.
- The app names its answerers in config, each with its adapter, model and limits, and routes list them by name. An optional default route answers every question without a route of its own. With no default route, a question with no route fails when config loads.
- Config is data the app supplies, from files or from code. Routes and budgets are set per app, per tenant and per subject, and the narrowest scope wins.
- Every answerer declares its capabilities, such as structured output and context size, and reports the usage and cost of each answer. A route that gives a question an answerer without a capability it needs fails when config loads.
- Each answerer can have a limit on calls at once and calls per minute, with no limit by default. Calls over a limit wait in a queue, and a call that waits past its question's time budget counts as a timeout.
- Budgets cap the cost and time of each question, with no cap by default, and the meter counts calls and spend per subject and per app.

## Consequences

- One app runs on a small model, a large model, a local model, the host or people, without a code change. Tenants can bring their own provider keys and models.
- Host answers arrive one round trip later, so the host suits interactive use better than bulk ranking.
- When the app learns, an answer a person gives becomes a label to compare the model's answer against.

## Alternatives

- **Model names in code:** simple, but it ties the flow to one setup and leaves the choice of model untested.
- **MCP sampling for the host:** the protocol's own path, and deprecated.
- **An adapter for every provider:** the best fit for each, but every provider's API changes become Rightloop's to track, which gateways and provider SDKs already do.
- **A gateway as the only answerer:** covers providers, but not the host or a person.
