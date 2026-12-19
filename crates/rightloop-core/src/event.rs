use jiff::ZonedDateTime;
use uuid::Uuid;

use crate::seq::Seq;
use crate::subject::SubjectId;

/// Identifies one event across every journal.
#[derive(Debug, PartialEq, Clone, Copy, Eq, Hash)]
pub struct EventId(Uuid);

impl EventId {
    /// Makes a new id that sorts after the ids made before it.
    ///
    /// The caller makes the id, so a retried append carries the same id and is not recorded twice.
    #[must_use]
    pub fn generate() -> Self {
        EventId(Uuid::now_v7())
    }
}

/// Something that happened, before the store records it.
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

/// An event as its journal holds it: the event, its subject and its position.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordedEvent {
    subject: SubjectId,
    seq: Seq,
    event: Event,
}

impl RecordedEvent {
    /// Places `event` at `seq` in the journal of `subject`, for a [`Store`](crate::Store) to return.
    #[must_use]
    pub fn new(subject: SubjectId, seq: Seq, event: Event) -> Self {
        RecordedEvent {
            subject,
            seq,
            event,
        }
    }

    /// The event's position in its journal.
    #[must_use]
    pub fn seq(&self) -> Seq {
        self.seq
    }

    /// The subject whose journal holds the event.
    #[must_use]
    pub fn subject(&self) -> &SubjectId {
        &self.subject
    }

    /// The event itself.
    #[must_use]
    pub fn event(&self) -> &Event {
        &self.event
    }
}
