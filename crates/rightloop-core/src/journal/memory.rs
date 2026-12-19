use std::collections::{HashMap, HashSet};

use super::{AppendError, StorageError, Store};
use crate::event::{Event, EventId, RecordedEvent};
use crate::seq::Seq;
use crate::subject::SubjectId;

#[derive(Default)]
pub(super) struct MemoryStore {
    journals: HashMap<SubjectId, Vec<RecordedEvent>>,
}

impl Store for MemoryStore {
    fn read(&self, subject: &SubjectId, after: Seq) -> Result<Vec<RecordedEvent>, StorageError> {
        Ok(match self.journals.get(subject) {
            None => Vec::new(),
            Some(journal) => journal
                .iter()
                .filter(|recorded| recorded.seq() > after)
                .cloned()
                .collect(),
        })
    }

    fn append(
        &mut self,
        subject: SubjectId,
        expects: Seq,
        events: Vec<Event>,
    ) -> Result<Vec<RecordedEvent>, AppendError> {
        if events.is_empty() {
            return Err(AppendError::NoEvents);
        }

        let journal = self.journals.entry(subject.clone()).or_default();
        let actual = journal.last().map_or(Seq::zero(), RecordedEvent::seq);
        if actual != expects {
            return Err(AppendError::Conflict {
                expected: expects,
                actual,
            });
        }

        let recorded = record(&subject, journal, events)?;
        journal.extend(recorded.iter().cloned());
        Ok(recorded)
    }
}

fn record(
    subject: &SubjectId,
    journal: &[RecordedEvent],
    events: Vec<Event>,
) -> Result<Vec<RecordedEvent>, AppendError> {
    let mut seen: HashSet<EventId> = journal.iter().map(|recorded| recorded.event().id).collect();
    let mut seq = journal.last().map_or(Seq::zero(), RecordedEvent::seq);
    let mut recorded = Vec::new();

    for event in events {
        if !seen.insert(event.id) {
            return Err(AppendError::DuplicatedEventId(event.id));
        }

        seq = seq.next().ok_or(AppendError::JournalFull)?;
        recorded.push(RecordedEvent::new(subject.clone(), seq, event));
    }

    Ok(recorded)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn subject() -> SubjectId {
        SubjectId::new(String::from("conversation-17")).unwrap()
    }

    fn event() -> Event {
        Event {
            id: EventId::generate(),
            time: "2026-12-18T21:00:00-05:00[America/New_York]"
                .parse()
                .unwrap(),
            kind: String::from("message"),
            payload: b"something jazzy".to_vec(),
        }
    }

    fn everything_in(store: &MemoryStore) -> Vec<RecordedEvent> {
        store.read(&subject(), Seq::zero()).unwrap()
    }

    #[test]
    fn reading_an_unknown_subject_is_empty() {
        let store = MemoryStore::default();
        assert_eq!(everything_in(&store), Vec::new());
    }

    #[test]
    fn first_event_gets_seq_1() {
        let mut store = MemoryStore::default();
        let recorded = store.append(subject(), Seq::zero(), vec![event()]).unwrap();

        assert_eq!(recorded[0].seq().value(), 1);
    }

    #[test]
    fn rejects_a_stale_expects() {
        let mut store = MemoryStore::default();
        let first = store.append(subject(), Seq::zero(), vec![event()]).unwrap();
        let result = store.append(subject(), Seq::zero(), vec![event()]);

        assert_eq!(
            result,
            Err(AppendError::Conflict {
                expected: Seq::zero(),
                actual: first[0].seq()
            })
        );
    }

    #[test]
    fn a_rejected_batch_saves_nothing() {
        let mut store = MemoryStore::default();
        let twice = event();
        let result = store.append(subject(), Seq::zero(), vec![event(), twice.clone(), twice]);

        assert!(result.is_err());
        assert_eq!(everything_in(&store), Vec::new());
    }

    #[test]
    fn read_returns_what_was_appended() {
        let mut store = MemoryStore::default();

        let subject = subject();
        let seq = Seq::zero();

        let result = store
            .append(subject.clone(), seq, vec![event(), event()])
            .unwrap();

        assert_eq!(store.read(&subject, seq).unwrap(), result);
    }

    #[test]
    fn read_returns_only_events_after_the_given_seq() {
        let mut store = MemoryStore::default();
        let subject = subject();

        let first = store
            .append(subject.clone(), Seq::zero(), vec![event()])
            .unwrap();
        let after_first = first[0].seq();
        let second = store
            .append(subject.clone(), after_first, vec![event()])
            .unwrap();

        assert_eq!(store.read(&subject, after_first).unwrap(), second);
    }

    #[test]
    fn rejects_no_events() {
        let mut store = MemoryStore::default();
        let result = store.append(subject(), Seq::zero(), vec![]);
        assert_eq!(result, Err(AppendError::NoEvents));
    }

    #[test]
    fn rejects_an_id_already_in_the_journal() {
        let mut store = MemoryStore::default();
        let event = event();
        let id = event.id;

        let first = store
            .append(subject(), Seq::zero(), vec![event.clone()])
            .unwrap();
        let second = store.append(subject(), first[0].seq(), vec![event]);

        assert_eq!(second, Err(AppendError::DuplicatedEventId(id)));
    }
}
