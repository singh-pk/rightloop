# Concepts

Every other doc uses these terms as defined here.

## Flow

| Term | Meaning |
| --- | --- |
| App | Code that builds its state from events and returns the next step. |
| Subject | Whose work this is: a person, account, conversation or tenant. Each subject has its own journal. |
| Event | Something that happened: a message, answer, approval, tool result, timer or effect outcome. |
| Journal | An append-only log of events: one per subject, and one for the app's config and learning. Every other record is built from them. |
| Step | What the app wants next, returned as a value. The kinds are listed under [Steps](#steps). |
| `fold` | The app's pure function from state and event to new state. The core stores snapshots of its result. |
| `next` | The app's pure function from state and event to step. |
| Executor | The part of the core that carries out each step and writes its result back as an event. |
| Hook | App code the core runs through its client: `fold`, `next`, a tool, check, verifier, source, answerer or custom step. |
| Activation | A unit of work the core hands a client: an event for `fold` and `next`, or another hook to run. |
| Job | Timed work that runs on a schedule, outside `next`. |

## Steps

| Step | What it does |
| --- | --- |
| `reply` | Sends a message to the person. |
| `ask` | Asks the person for the slots that are missing. |
| `infer` | Asks an answerer a question and waits for the checked answer. |
| `agent` | Lets a model pick among listed tools for a set number of turns and a budget, then returns to `next`. |
| `call` | Runs a tool that reads and changes nothing outside the app. |
| `effect` | Runs an effect through its gate and the ledger. |
| `rank` | Runs a named pipeline over records. |
| `parallel` | Runs several steps at once and returns when all finish. |
| `wait` | Pauses until an event arrives or a time passes. |
| `handoff` | Gives the conversation to a person until they hand it back. |
| `done` | Ends the work for this event. |

Apps add their own step kinds, carried out by their own hooks.

## People and preferences

| Term | Meaning |
| --- | --- |
| Slot | A typed field about the subject, with its source, confidence, provenance, staleness and policy. A hard slot is a constraint that filters, and a soft slot is a preference that scores. |
| Standard slot | A slot every subject has, which the core uses by default: language, timezone, locale and currency. |
| Stated slot | A value the person gave. |
| Inferred slot | A value a model read from what the person shared, such as a resume, before the person confirms it. |
| Learned slot | A value drawn from the person's signals over time. |
| Default slot | A value the app sets when the person has given none. |
| Fact | A slot with an id that drafts cite. |
| Inbox | Items waiting for a person: approvals, questions and handoffs. |
| Handoff | A conversation a person has taken over from the app, until they hand it back. |

## Questions and answers

| Term | Meaning |
| --- | --- |
| Question | A named, typed request for a judgment: schema, context, allowed references, validators, and the `call` tools its answerer may use. Its name selects its route. |
| Answerer | What answers a question: a provider model, the host AI over MCP, a person, a judge or a cache. |
| Judge | An answerer that grades another answer against a rubric, for checks and evals. |
| Host | The person's own AI app, connected over MCP. |
| Answer | A validated reply to a question, stored with who gave it. |
| Route | The answerers a question goes to, in order, set in config. |
| Budget | A cap on the cost and time of answering a question. |
| Meter | The count of model calls and spend per subject and per app. |

## Data and ranking

| Term | Meaning |
| --- | --- |
| Source | Where outside items come from: an API, a feed, a page or a tool. |
| Record | A typed item extracted from a source. |
| Untrusted | Content from outside the app. It is guarded on entry and carries taint. |
| Taint | A label untrusted content puts on every value derived from it, in the core and in the client types. |
| Declassify | A call in app code that clears taint from a value, with a reason the journal records. |
| Pipeline | A named chain of stages over records, arranged by the app from built-in stages and its own. The built-in stages are extract, dedupe, filter, score, pool, rerank and decide. Score combines features, soft scores from 0 to 1 with explanations, by weights. Decide maps score ranges, called bands, to outcomes the app names, such as auto, approve, log or drop. |
| Filter | A hard rule that drops a record and records why. |
| Pool | The top records per group, so one group never buries another. |
| Decision trace | Every stage's verdict on one record, with the config version that made it. |

## Actions and checks

| Term | Meaning |
| --- | --- |
| Effect | A change outside the app: a send, post, booking, payment or submission. |
| Check | A rule that judges an effect or inbound data and returns a verdict. |
| Gate | An ordered chain of checks. The first verdict other than pass wins. |
| Pacing | A built-in check, which an app adds to a gate, that holds effects to rate limits and allowed windows in the subject's timezone. |
| Verdict | `pass`, `fix`, `clarify`, `defer`, `queue` or `stop`. |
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
