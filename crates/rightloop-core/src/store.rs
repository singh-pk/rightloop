use crate::{EventId, RecordedEvent, Seq, SubjectId};

/// A failure of the storage behind a [`Store`], such as a lost connection or a full disk.
#[derive(Debug, PartialEq, thiserror::Error)]
#[error("storage failed: {0}")]
pub struct StorageError(String);

impl StorageError {
    /// Creates a storage error from the storage's own description of the failure.
    #[must_use]
    pub fn new(message: String) -> Self {
        StorageError(message)
    }
}

/// The reason [`Store::insert`] saved nothing.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum InsertError {
    /// Return it when the first row's seq does not follow the journal's end. Another insert came
    /// first.
    #[error("the journal ends at {}, not just before the first row", actual.value())]
    Conflict {
        /// Where the journal ends.
        actual: Seq,
    },

    /// Return it when a row's id is already in the journal. A unique constraint on the id
    /// detects it.
    #[error("event {0:?} is already in the journal")]
    DuplicatedEventId(EventId),

    /// Return it when the storage itself fails, with the storage's message in
    /// [`StorageError::new`].
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Saves and reads every subject's journal.
///
/// Apps do not call a store directly. A [`Journal`](crate::Journal) checks each batch and gives
/// its events their seqs, and the store saves them.
///
/// An implementation guarantees that:
///
/// - It checks the journal's end and the rows' ids and saves the rows atomically, in one
///   transaction or under one lock. Two writers to one journal then never both succeed.
/// - It saves every row of an insert or none.
/// - It reads rows in seq order.
///
/// Its futures are `Send`, so an app can run a journal in a task that moves between threads. An
/// implementation that holds a `std::sync::MutexGuard` across an `.await` does not compile,
/// because the guard is not `Send`.
///
/// # Examples
///
/// ```
/// use rightloop_core::{Seq, StorageError, Store, SubjectId};
///
/// async fn end<S: Store>(store: &S, subject: &SubjectId) -> Result<Seq, StorageError> {
///     let events = store.read(subject, Seq::zero()).await?;
///
///     Ok(events.last().map_or(Seq::zero(), |recorded| recorded.seq()))
/// }
/// ```
pub trait Store {
    /// Saves `rows` at the end of the journal of `subject`.
    ///
    /// # Errors
    ///
    /// - [`InsertError::Conflict`] if the first row's seq does not follow the journal's end.
    /// - [`InsertError::DuplicatedEventId`] if a row's id is already in the journal.
    /// - [`InsertError::Storage`] if the storage fails.
    fn insert(
        &self,
        subject: &SubjectId,
        rows: &[RecordedEvent],
    ) -> impl Future<Output = Result<(), InsertError>> + Send;

    /// Returns the events of the journal of `subject` after `after`, in seq order.
    ///
    /// # Errors
    ///
    /// - [`StorageError`] if the storage fails.
    fn read(
        &self,
        subject: &SubjectId,
        after: Seq,
    ) -> impl Future<Output = Result<Vec<RecordedEvent>, StorageError>> + Send;
}
