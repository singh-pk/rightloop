use std::collections::HashSet;

use crate::{Event, EventId, InsertError, RecordedEvent, Seq, StorageError, Store, SubjectId};

/// The reason [`Journal::append`] recorded nothing.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum AppendError {
    /// An empty batch has nothing to record, so it points at a bug in the caller.
    #[error("the batch has no events")]
    NoEvents,

    /// Another append came first, so the journal does not end where the caller expected.
    ///
    /// The caller reads the events after `expected`. If an earlier try of this append was
    /// recorded, its ids are there.
    #[error("the journal ends at {}, not at the expected {}", actual.value(), expected.value())]
    Conflict {
        /// Where the caller expected the journal to end.
        expected: Seq,

        /// Where the journal ends.
        actual: Seq,
    },

    /// Each event needs its own id from [`EventId::generate`]. The usual cause is appending the
    /// same event value twice.
    #[error("event {0:?} is already in the journal or the batch")]
    DuplicatedEventId(EventId),

    /// A journal holds `u64::MAX` events, so no real journal reaches this.
    #[error("the journal has no seqs left")]
    JournalFull,

    /// Nothing tells the caller whether the append was recorded. Retrying is safe: if it was
    /// recorded, the retry gets a [`Conflict`](AppendError::Conflict) and finds its own ids.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Every subject's journal, saved in a [`Store`].
///
/// The journal checks each batch and gives its events their seqs, and the store saves them.
/// Any store works, including one the app writes for its own database.
pub struct Journal<S> {
    store: S,
}

impl<S: Store> Journal<S> {
    /// Creates a journal that saves to `store`.
    #[must_use]
    pub fn new(store: S) -> Self {
        Journal { store }
    }

    /// Appends `events` to the end of the journal of `subject`, and returns them with their seqs.
    ///
    /// The events get the seqs after `expects`. They are recorded all together or not at all.
    ///
    /// # Errors
    ///
    /// - [`AppendError::NoEvents`] if `events` is empty.
    /// - [`AppendError::Conflict`] if the journal does not end at `expects`.
    /// - [`AppendError::DuplicatedEventId`] if an id is twice in `events`, or already in the
    ///   journal.
    /// - [`AppendError::JournalFull`] if the journal has no seqs left.
    /// - [`AppendError::Storage`] if the store fails.
    pub async fn append(
        &self,
        subject: &SubjectId,
        expects: Seq,
        events: Vec<Event>,
    ) -> Result<Vec<RecordedEvent>, AppendError> {
        check_batch(&events)?;
        let rows = rows_after(expects, subject, events)?;

        self.store
            .insert(subject, &rows)
            .await
            .map_err(|error| to_append_error(error, expects))?;

        Ok(rows)
    }

    /// Returns the events of the journal of `subject` after `after`, in seq order.
    ///
    /// # Errors
    ///
    /// - [`StorageError`] if the store fails.
    pub async fn read(
        &self,
        subject: &SubjectId,
        after: Seq,
    ) -> Result<Vec<RecordedEvent>, StorageError> {
        self.store.read(subject, after).await
    }
}

fn check_batch(events: &[Event]) -> Result<(), AppendError> {
    if events.is_empty() {
        return Err(AppendError::NoEvents);
    }

    let mut seen = HashSet::new();
    match events.iter().find(|event| !seen.insert(event.id)) {
        Some(event) => Err(AppendError::DuplicatedEventId(event.id)),
        None => Ok(()),
    }
}

fn rows_after(
    expects: Seq,
    subject: &SubjectId,
    events: Vec<Event>,
) -> Result<Vec<RecordedEvent>, AppendError> {
    let mut seq = expects;

    events
        .into_iter()
        .map(|event| {
            seq = seq.next().ok_or(AppendError::JournalFull)?;
            Ok(RecordedEvent::new(subject.clone(), seq, event))
        })
        .collect()
}

fn to_append_error(error: InsertError, expected: Seq) -> AppendError {
    match error {
        InsertError::Conflict { actual } => AppendError::Conflict { expected, actual },
        InsertError::DuplicatedEventId(id) => AppendError::DuplicatedEventId(id),
        InsertError::Storage(error) => AppendError::Storage(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{MemoryStore, event, seq, subject};

    fn journal() -> Journal<MemoryStore> {
        Journal::new(MemoryStore::default())
    }

    async fn append_one(
        journal: &Journal<MemoryStore>,
        expects: Seq,
    ) -> Result<Vec<RecordedEvent>, AppendError> {
        journal.append(&subject(), expects, vec![event()]).await
    }

    async fn everything_in(journal: &Journal<MemoryStore>) -> Vec<RecordedEvent> {
        journal.read(&subject(), Seq::zero()).await.unwrap()
    }

    #[tokio::test]
    async fn read_returns_nothing_for_an_unknown_subject() {
        let result = everything_in(&journal()).await;

        assert_eq!(result, Vec::new());
    }

    #[tokio::test]
    async fn first_event_gets_seq_one() {
        let recorded = append_one(&journal(), Seq::zero()).await.unwrap();

        assert_eq!(recorded[0].seq(), seq(1));
    }

    #[tokio::test]
    async fn read_returns_what_was_appended() {
        let journal = journal();
        let recorded = journal
            .append(&subject(), Seq::zero(), vec![event(), event()])
            .await
            .unwrap();

        let result = everything_in(&journal).await;

        assert_eq!(result, recorded);
    }

    #[tokio::test]
    async fn read_returns_only_events_after_the_given_seq() {
        let journal = journal();
        append_one(&journal, Seq::zero()).await.unwrap();
        let second = append_one(&journal, seq(1)).await.unwrap();

        let result = journal.read(&subject(), seq(1)).await.unwrap();

        assert_eq!(result, second);
    }

    #[tokio::test]
    async fn rejects_no_events() {
        let result = journal().append(&subject(), Seq::zero(), vec![]).await;

        assert_eq!(result, Err(AppendError::NoEvents));
    }

    #[tokio::test]
    async fn rejects_an_id_twice_in_the_batch() {
        let journal = journal();
        let twice = event();
        let id = twice.id;

        let result = journal
            .append(&subject(), Seq::zero(), vec![event(), twice.clone(), twice])
            .await;

        assert_eq!(result, Err(AppendError::DuplicatedEventId(id)));
        assert_eq!(everything_in(&journal).await, Vec::new());
    }

    #[tokio::test]
    async fn rejects_an_id_already_in_the_journal() {
        let journal = journal();
        let event = event();
        let id = event.id;
        journal
            .append(&subject(), Seq::zero(), vec![event.clone()])
            .await
            .unwrap();

        let result = journal.append(&subject(), seq(1), vec![event]).await;

        assert_eq!(result, Err(AppendError::DuplicatedEventId(id)));
    }

    #[tokio::test]
    async fn rejects_a_stale_expects() {
        let journal = journal();
        append_one(&journal, Seq::zero()).await.unwrap();

        let result = append_one(&journal, Seq::zero()).await;

        assert_eq!(
            result,
            Err(AppendError::Conflict {
                expected: Seq::zero(),
                actual: seq(1)
            })
        );
    }

    #[tokio::test]
    async fn rejects_an_expects_past_the_end() {
        let result = append_one(&journal(), seq(5)).await;

        assert_eq!(
            result,
            Err(AppendError::Conflict {
                expected: seq(5),
                actual: Seq::zero()
            })
        );
    }

    #[test]
    fn a_storage_error_keeps_the_storage_message() {
        let error = AppendError::from(StorageError::new(String::from("disk full")));

        assert_eq!(error.to_string(), "storage failed: disk full");
    }

    #[test]
    fn a_conflict_names_both_seqs() {
        let error = AppendError::Conflict {
            expected: Seq::zero(),
            actual: seq(1),
        };

        assert_eq!(
            error.to_string(),
            "the journal ends at 1, not at the expected 0"
        );
    }
}
