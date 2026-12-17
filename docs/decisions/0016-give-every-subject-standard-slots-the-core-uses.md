# 0016. Give every subject standard slots the core uses

## Context

Language, timezone and locale shape every reply, question, schedule and sending window.
Left to each app, they are passed by hand and forgotten.
People switch languages within one conversation, and outside content arrives in many languages.

## Decision

- Every subject has standard [slots](../concepts.md#people-and-preferences): language, timezone and locale. Apps add their own slots and set defaults for the standard ones.
- The core passes the standard slots to every question and reply, uses the timezone for waits, jobs and sending windows, and formats dates, numbers and currency by locale.
- Language detection runs on the person's messages and on records from sources, each opted into per app. It uses a fast detector, not a model, and fills an inferred value with its confidence.
- A per-app setting chooses whether replies follow the language of the latest message or the preferred language.
- A built-in check confirms that a draft is in the reply's language.

## Consequences

- Apps get language, time and format handling without writing it.
- A stated language always wins over a detected one ([0013](0013-keep-stated-and-learned-preferences-apart.md)).
- Detection on records lets a pipeline match or translate records in other languages.
- Short messages detect poorly, so a detection below a confidence floor leaves the slot unchanged.
