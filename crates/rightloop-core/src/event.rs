use jiff::ZonedDateTime;
use uuid::Uuid;

use crate::seq::Seq;
use crate::subject::SubjectId;

/// Identifies one event across every journal.
#[derive(Debug, PartialEq, Clone, Copy, Eq, Hash)]
pub struct EventId(Uuid);

impl EventId {
    /// Creates a new id that sorts after the ids created before it.
    ///
    /// The app creates the id before it appends. A retried append then carries the same id, and
    /// is not recorded twice.
    #[must_use]
    pub fn generate() -> Self {
        EventId(Uuid::now_v7())
    }
}

/// Something that happened, before a journal records it.
#[derive(Debug, PartialEq, Clone)]
pub struct Event {
    /// Identifies this event.
    pub id: EventId,

    /// When it happened, in the subject's time zone.
    pub time: ZonedDateTime,

    /// What sort of thing happened, such as a message or an answer.
    pub kind: String,

    /// The details, which only the app reads.
    pub payload: Vec<u8>,
}

/// An event as a journal holds it, with its subject and seq.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordedEvent {
    subject: SubjectId,
    seq: Seq,
    event: Event,
}

impl RecordedEvent {
    /// Creates the record of `event` at `seq` in the journal of `subject`.
    ///
    /// A [`Store`](crate::Store) uses it to return the events it reads.
    #[must_use]
    pub fn new(subject: SubjectId, seq: Seq, event: Event) -> Self {
        RecordedEvent {
            subject,
            seq,
            event,
        }
    }

    /// Returns the event's seq in its journal.
    #[must_use]
    pub fn seq(&self) -> Seq {
        self.seq
    }

    /// Returns the subject whose journal holds the event.
    #[must_use]
    pub fn subject(&self) -> &SubjectId {
        &self.subject
    }

    /// Returns the event itself.
    #[must_use]
    pub fn event(&self) -> &Event {
        &self.event
    }
}
