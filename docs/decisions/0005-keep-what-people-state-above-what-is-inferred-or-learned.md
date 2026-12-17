# 0005. Keep what people state above what is inferred or learned

## Context

An app that learns from behavior can drift from what a person said they want.
A person who said "no night shifts" should never get one because they clicked a few.
Language, timezone, locale and currency shape every reply, question, schedule and sending window, and left to each app they are passed by hand and forgotten.
`next` is pure, so it cannot read the clock to know what "this Saturday" means.

## Decision

- Every [slot](../concepts.md#people-and-preferences) records its source: stated, inferred, learned or default. Inferred, learned and default values are soft and never override a stated hard constraint.
- An inferred or learned value that conflicts with a stated one becomes a question for the person.
- Every subject has standard slots: language, timezone, locale and currency. Currency defaults from locale. Apps add their own slots and set defaults for the standard ones.
- Timezone and locale come from what the client reports, and every event carries its time and the subject's timezone.
- The core passes the standard slots to every question and reply, and uses the timezone for waits, jobs and sending windows.
- Money is an amount in minor units with a currency code, and a time is an instant with a zone.
- Language detection runs on the person's messages and on records from sources, each opted into per app. A fast detector, not a model, fills an inferred value with its confidence, and leaves the slot unchanged below a confidence floor.
- A per-app setting chooses whether replies follow the language of the latest message or the preferred language, and a built-in check confirms that a draft is in the reply's language.

## Consequences

- People keep control of their preferences. Learning acts on ranking and tie-breaks, and changes to hard rules come from people.
- Apps get language and time handling without writing it, and resolve relative dates inside a pure `next`.
- Formatting for display, reading the person's words into slots, and currency conversion stay with the app.
- Detection on records lets a pipeline match or translate records in other languages.

## Alternatives

- **One value per preference, overwritten by the latest signal:** simple, but a few clicks can silently undo what a person said.
- **Language, time and locale left to each app:** less core code, but every app writes it again and some forget.
- **Detecting language with a model:** better on short text, but slow and costly on every message.
