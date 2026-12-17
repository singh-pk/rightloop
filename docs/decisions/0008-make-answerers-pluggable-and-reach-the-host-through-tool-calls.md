# 0008. Make answerers pluggable and reach the host through tool calls

## Context

Some apps pay for their own model calls, some run inside a person's own AI app, and some questions only a person can answer.
MCP sampling, the protocol's way for a server to ask the host's model, is deprecated in the [2026-07-28 specification](https://modelcontextprotocol.io/specification/2026-07-28/changelog).
Its multi round-trip requests carry only sampling and elicitation, so they give no other path to the host's model.

## Decision

- An [answerer](../concepts.md#questions-and-answers) trait answers questions. Built-ins are provider, host, person, judge, cache and chains of these.
- The host answerer returns the question as a tool result with its schema, and the host's next tool call carries the answer.
- Every answer is validated the same way whoever gave it.

## Consequences

- One app runs on an API key, inside a person's AI app, or with people answering, with no change to its flow.
- Host answers arrive one round trip later, so the host flow suits interactive use better than bulk ranking.
- An answer a person gives becomes a label, and the model's answer to the same question becomes a prediction to compare.
