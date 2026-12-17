# Concepts

Every other doc uses these terms as defined here.

## Flow

| Term | Meaning |
| --- | --- |
| App | Code that folds events into its state and returns the next step. |
| Subject | Whose work this is: a person, account, conversation or tenant. Each subject has its own journal. |
| Event | Something that happened: a message, answer, approval, tool result, timer or effect outcome. |
| Journal | The append-only log of a subject's events. Every other record is built from it. |
| Step | What the app wants next, returned as a value: reply, ask, infer, call, effect, rank, parallel, wait, handoff or done. |
| `next` | The app's pure function from state and event to step. |
| Job | Timed work that runs on a schedule, outside `next`. |

## People and preferences

| Term | Meaning |
| --- | --- |
| Slot | A typed field about the subject, with its source, confidence, provenance, staleness and policy. |
| Stated slot | A value the person gave. |
| Inferred slot | A value a model read from what the person shared, such as a resume, before the person confirms it. |
| Learned slot | A value drawn from the person's signals over time. |
| Default slot | A value the app sets when the person has given none. |
| Fact | A slot with an id that drafts cite. |
| Inbox | Items waiting for a person: approvals, questions, escalations and handoffs. |

## Questions and answers

| Term | Meaning |
| --- | --- |
| Question | A typed request for a judgment: schema, context, allowed references, validators and an answerer policy. |
| Answerer | What answers a question: a provider model, the host AI over MCP, a person, a judge or a cache. |
| Host | The person's own AI app, connected over MCP. |
| Answer | A validated reply to a question, stored with who gave it. |

## Data and ranking

| Term | Meaning |
| --- | --- |
| Source | Where outside items come from: an API, a feed, a page or a tool. |
| Record | A typed item extracted from a source. |
| Untrusted | Content from outside the app. It is guarded on entry and carries taint. |
| Taint | The mark untrusted content leaves on every value derived from it. |
| Pipeline | A named chain of stages over records: extract, dedupe, filter, score, pool, rerank, decide. |
| Filter | A hard rule that drops a record and records why. |
| Feature | A soft score from 0 to 1 with an explanation, combined by weights. |
| Pool | The top records per group, so one group never buries another. |
| Band | A score range mapped to an outcome: auto, approve, log or drop. |
| Decision trace | Every stage's verdict on one record, with the config version that made it. |

## Actions and checks

| Term | Meaning |
| --- | --- |
| Effect | A change outside the app: a send, post, booking, payment or submission. |
| Check | A rule that judges an effect or inbound data and returns a verdict. |
| Gate | An ordered chain of checks. The first verdict other than pass wins. |
| Verdict | `pass`, `fix`, `ask`, `defer`, `queue` or `stop`. |
| Ledger | The record of every effect and its state, written before each attempt. |
| Verifier | A read-back that settles an effect whose outcome is unknown. |
| Receipt | What an effect actually sent or submitted. |

## Learning

| Term | Meaning |
| --- | --- |
| Signal | A human or outcome event about a decision: approve, reject, edit, label, click, reply. |
| Label | A signal tied to the decision trace it is about. |
| Prediction | A model's answer to a question a person also answered. |
| Learner | Code that turns labels into a proposal. |
| Proposal | A change to config, with the evidence for it. |
| Eval gate | A replay of labeled decisions that a proposal must pass before it is promoted. |
| Config version | A numbered set of thresholds, weights, rules and prompts. Every decision records one. |
