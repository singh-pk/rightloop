# 0016. Give every subject standard slots the core uses

## Context

Language, timezone, locale and currency shape every reply, question, schedule and sending window.
`next` is pure, so it cannot read the clock to know what "this Saturday" means.
Left to each app, they are passed by hand and forgotten.
People switch languages within one conversation, and outside content arrives in many languages.

## Decision

- Every subject has standard [slots](../concepts.md#people-and-preferences): language, timezone, locale and currency. Currency defaults from locale. Apps add their own slots and set defaults for the standard ones.
- Timezone and locale come from what the client reports, such as the browser's or phone's settings.
- Every event carries its time and the subject's timezone.
- The core passes the standard slots to every question and reply, and uses the timezone for waits, jobs and sending windows.
- Money is an amount in minor units with a currency code, and a time is an instant with a zone, both defined in the spec ([0010](0010-define-every-boundary-type-in-one-protobuf-spec.md)).
- Language detection runs on the person's messages and on records from sources, each opted into per app. It uses a fast detector, not a model, and fills an inferred value with its confidence.
- A per-app setting chooses whether replies follow the language of the latest message or the preferred language.
- A built-in check confirms that a draft is in the reply's language.

## Consequences

- Apps get language and time handling without writing it, and resolve relative dates inside a pure `next`.
- Formatting for display, reading the person's words into slots, and currency conversion stay with the app.
- A stated language always wins over a detected one ([0013](0013-keep-stated-and-learned-preferences-apart.md)).
- Detection on records lets a pipeline match or translate records in other languages.
- Short messages detect poorly, so a detection below a confidence floor leaves the slot unchanged.
