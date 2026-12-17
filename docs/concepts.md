# Concepts

Every other doc uses these terms as defined here.

## Flow

| Term | Meaning |
| --- | --- |
| App | Code that builds its state from events and returns the next step. |
| Subject | Whose work this is: a person, account or conversation. Each subject has its own journal. |
| Tenant | A group of subjects, such as one customer of the app, with its own config scope and provider keys. |
| Event | Something that happened: a message, answer, approval, tool result, timer or effect outcome. |
| Journal | An append-only log of events: one per subject, and one for the app's config and learning. Every other record is built from them. |
| Step | What the app wants next, returned as a value. The kinds are listed under [Steps](#steps). |
| `fold` | The app's pure function from state and event to new state. |
| `next` | The app's pure function from state and event to step. |
| Decision | A step `next` returns, or a pipeline's outcome for one record. |
| Inputs hash | The hash of the state, event and records a decision was made from. |
| Executor | The part of the core that carries out each step and writes its result back as an event. |
| Hook | App code a client runs when the core hands it an activation, such as `fold`, `next`, a tool or a check. |
| Activation | A unit of work the core hands a client: an event for `fold` and `next`, or another hook to run. |
| Job | A timer event on a schedule, delivered to `next` for a subject or for the app, whose steps pass the same gates. |
| Conformance suite | The tests every client and every replacement module passes: the use cases in `examples/`, and the guarantees. |

## Steps

| Step | What it does |
| --- | --- |
| `reply` | Sends a message to the person. |
| `ask` | Asks the person for the slots that are missing. |
| `infer` | Asks an answerer a question and waits for the checked answer. |
| `agent` | Lets a model pick among listed tools for a set number of turns and a budget, then returns to `next`. |
| `call` | Runs a tool that reads data and changes nothing outside the app. |
| `effect` | Runs an effect through its gate and the ledger. |
| `rank` | Runs a named pipeline over records. |
| `parallel` | Runs several steps at once and returns when all finish. |
| `wait` | Pauses until an event arrives or a time passes. |
| `handoff` | Gives the conversation to a person until they hand it back. |
| `done` | Ends the work for this event. |

## People and preferences

| Term | Meaning |
| --- | --- |
| Slot | A typed field about the subject, with its value's source, confidence and staleness. A hard slot is a constraint that filters, and a soft slot is a preference that scores. |
| Source of a value | Where a slot's value came from: stated by the person, inferred by a model from what the person shared, learned from their signals, or a default the app sets. |
| Standard slot | A slot every subject has, which the core uses by default. |
| Fact | A slot value or record with an id that a draft cites. |
| Inbox | Items waiting for a person: approvals, questions, unknown outcomes and handoffs. |

## Questions and answers

| Term | Meaning |
| --- | --- |
| Question | A named, typed request for a judgment: schema, context, allowed references, validators, and the `call` tools its answerer may use. Its name selects its route. |
| Answerer | What answers a question: a provider model, the host AI over MCP, a person, a judge or a cache. It declares its capabilities and reports each answer's usage and cost. |
| Judge | An answerer that grades another answer against a rubric, for checks and evals. |
| Host | The person's own AI app, connected over MCP. |
| Answer | A validated reply to a question, stored with who gave it. |
| Route | The answerers a question goes to, in order, set in config. |
| Budget | A cap on the cost and time of answering a question. |
| Meter | The count of model calls and spend per subject and per app. |

## Data and ranking

| Term | Meaning |
| --- | --- |
| Source | Where records come from: an API, a feed, a page or a tool. Every source is outside content unless the app marks it as trusted. |
| Record | A typed item extracted from a source. |
| Taint | A label that content from outside the app puts on every value derived from it, in the core and in the client types. |
| Declassify | A call in app code that clears taint from a value, with a reason the journal records. |
| Pipeline | A named chain of stages over records, arranged by the app from built-in stages and its own. The built-in stages are extract, dedupe, filter, score, pool, rerank and decide. Score combines soft scores from 0 to 1, each with an explanation, by weights. Decide maps score ranges to outcomes the app names, such as auto, approve, log or drop. |
| Filter | A hard rule that drops a record and records why. |
| Pool | The top records per group, so one group never buries another. |
| Decision trace | Every stage's verdict on one record, with the config version that made it. |

## Actions and checks

| Term | Meaning |
| --- | --- |
| Tool | App code a step runs to read or change something outside the app. The app declares each tool as `call` or as an effect tool. |
| Effect | A change outside the app: a send, post, booking, payment or submission. An effect tool makes one. |
| Check | A rule that judges an effect or inbound data and returns a verdict. |
| Gate | An ordered chain of checks. The first verdict other than pass wins. Each effect tool has a gate, replies pass a reply gate, and outside content passes an inbound gate. |
| Approval | A person's yes to one exact effect, recorded with who gave it and the hash of what they approved. |
| Pacing | A built-in check, which an app adds to a gate, that holds effects to rate limits and allowed windows. |
| Verdict | `pass`, `fix`, `clarify`, `defer`, `queue` or `stop`. |
| Ledger | The record of every effect and its state, written before each attempt. |
| Verifier | A read-back that settles an effect whose outcome is unknown. |

## Learning

| Term | Meaning |
| --- | --- |
| Signal | A human or outcome event about a decision: approve, reject, edit, label, click, reply. |
| Label | A signal tied to the decision trace it is about. |
| Learner | Code that turns labels into a proposal. |
| Proposal | A change to config, with the evidence for it. |
| Eval gate | A replay of labeled decisions that a proposal must pass before it is promoted. |
| Config version | A numbered set of thresholds, weights, rules and prompts. Every decision records one. |
