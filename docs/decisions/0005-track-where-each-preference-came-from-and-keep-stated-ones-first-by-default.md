# 0005. Track where each preference came from and keep stated ones first by default

## Context

An app that learns from behavior can drift from what a person said they want.
A person who said "no night shifts" should never get one because they clicked a few.
Other apps want behavior to win, such as a music app where listening history outranks a genre picked years ago.
Language, timezone, locale and currency shape every reply, question, schedule and sending window, and left to each app they are passed by hand and forgotten.
`next` is pure, so it cannot read the clock to know what "this Saturday" means.

## Decision

- Every [slot](../concepts.md#people-and-preferences) value records its source: stated, inferred, learned or default.
- By default, a stated value wins over values from every other source, and a conflict with a stated value becomes a question for the person. The app can change the order for each slot, or keep the stated value without asking, or only log the conflict.
- Every subject has standard slots: language, timezone, locale and currency. Currency follows locale unless the app or the person sets it. Apps add their own slots and set defaults for the standard ones.
- By default, timezone and locale come from what the client reports, and the app can set them itself. Every event carries its time and the subject's timezone.
- By default, the core passes the standard slots to every question, and an app can leave them out per question.
- By default, waits, jobs and sending windows use the subject's timezone, and the app can set another for each one.
- Money is an amount in minor units with a currency code, and a time is an instant with a zone.
- Language detection on the person's messages and on records from sources is off until the app turns it on. A fast detector, not a model, fills an inferred value with its confidence, and leaves the slot unchanged below a confidence floor the app sets, 0.8 by default.
- An app setting chooses whether replies follow the language of the latest message, the default, or the preferred language. A built-in check, which the app adds to a gate, confirms that a draft is in the reply's language.

## Consequences

- People keep control of their preferences unless the app chooses otherwise, and the source of every value is on record either way.
- Apps get language and time handling without writing it, and resolve relative dates inside a pure `next`.
- Formatting for display, reading the person's words into slots, and currency conversion stay with the app.
- Detection on records lets a pipeline match or translate records in other languages.

## Alternatives

- **One value per preference, overwritten by the latest signal:** simple, but a few clicks can silently undo what a person said, and nothing shows where a value came from.
- **A fixed order with no override:** protects what people state, but forbids apps where behavior should win.
- **Language, time and locale left to each app:** less core code, but every app writes it again and some forget.
- **Detecting language with a model:** better on short text, but slow and costly on every message.
