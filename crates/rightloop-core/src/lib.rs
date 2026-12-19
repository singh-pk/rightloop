//! The journal: each subject's append-only list of events, and the [`Store`] that keeps it.
//!
//! The terms used here are defined in the
//! [concepts](https://github.com/singh-pk/rightloop/blob/main/docs/concepts.md).

mod event;
mod journal;
mod seq;
mod subject;

pub use event::{Event, EventId, RecordedEvent};
pub use journal::{AppendError, StorageError, Store};
pub use seq::Seq;
pub use subject::{SubjectId, SubjectIdError};
