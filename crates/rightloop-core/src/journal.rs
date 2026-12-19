use crate::{
    event::{Event, EventId, RecordedEvent},
    seq::Seq,
    subject::SubjectId,
};

/// A failure of the storage behind a [`Store`], such as a lost connection or a full disk.
#[derive(Debug, PartialEq, thiserror::Error)]
#[error("storage failed: {0}")]
pub struct StorageError(String);

impl StorageError {
    /// Wraps the storage's own description of the failure.
    #[must_use]
    pub fn new(message: String) -> Self {
        StorageError(message)
    }
}

/// Why [`Store::append`] recorded nothing.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum AppendError {
    /// An empty batch has nothing to record, so it points at a bug in the caller.
    #[error("the batch has no events")]
    NoEvents,
    /// The journal does not end where the caller expected, because another append came first.
    ///
    /// The caller reads the events after `expected`, and finds its own ids there if an earlier try
    /// of this append was recorded.
    #[error("the journal ends at {}, not at the expected {}", actual.value(), expected.value())]
    Conflict {
        /// Where the caller expected the journal to end.
        expected: Seq,
        /// Where the journal ends.
        actual: Seq,
    },
    /// Each event needs its own id from [`EventId::generate`]. Appending the same event value twice
    /// is the usual cause.
    #[error("event {0:?} is already in the journal or the batch")]
    DuplicatedEventId(EventId),
    /// A journal holds `u64::MAX` events, so no real journal reaches this.
    #[error("the journal has no positions left")]
    JournalFull,
    /// Nothing tells the caller whether the append was recorded. Retrying it is safe: if it was,
    /// the retry gets a [`Conflict`](AppendError::Conflict) and finds its own ids.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Keeps every subject's journal.
///
/// A store records each batch whole or not at all, and gives its events the positions after
/// the journal's end. Callers pass the position they expect the journal to end at, so two
/// writers to one journal never both succeed.
///
/// # Examples
///
/// ```
/// use rightloop_core::{Seq, StorageError, Store, SubjectId};
///
/// fn end<S: Store>(store: &S, subject: &SubjectId) -> Result<Seq, StorageError> {
///     let events = store.read(subject, Seq::zero())?;
///
///     Ok(events.last().map_or(Seq::zero(), |recorded| recorded.seq()))
/// }
/// ```
pub trait Store {
    /// Records `events` at the end of the journal of `subject`, if it ends at `expects`.
    ///
    /// # Errors
    ///
    /// Returns an error when `events` is empty, the journal does not end at `expects`,
    /// an event's id is already in the journal, the journal has no positions left,
    /// or storage fails.
    fn append(
        &mut self,
        subject: SubjectId,
        expects: Seq,
        events: Vec<Event>,
    ) -> Result<Vec<RecordedEvent>, AppendError>;

    /// Returns the events of the journal of `subject` after `after`, in order.
    ///
    /// # Errors
    ///
    /// Returns an error when storage fails.
    fn read(&self, subject: &SubjectId, after: Seq) -> Result<Vec<RecordedEvent>, StorageError>;
}

#[cfg(test)]
mod memory;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_storage_error_keeps_the_storage_message() {
        let error = AppendError::from(StorageError::new(String::from("disk full")));

        assert_eq!(error.to_string(), "storage failed: disk full");
    }

    #[test]
    fn a_conflict_names_both_positions() {
        let expected = Seq::zero();
        let actual = Seq::zero().next().unwrap();
        let error = AppendError::Conflict { expected, actual };

        assert_eq!(
            error.to_string(),
            "the journal ends at 1, not at the expected 0"
        );
    }
}
