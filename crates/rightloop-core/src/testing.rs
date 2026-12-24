use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard};

use crate::{Event, EventId, InsertError, RecordedEvent, Seq, StorageError, Store, SubjectId};

pub(crate) fn subject() -> SubjectId {
    SubjectId::new(String::from("conversation-17")).unwrap()
}

pub(crate) fn event() -> Event {
    Event {
        id: EventId::generate(),
        time: "2026-12-18T21:00:00-05:00[America/New_York]"
            .parse()
            .unwrap(),
        kind: String::from("message"),
        payload: b"something jazzy".to_vec(),
    }
}

pub(crate) fn seq(value: u64) -> Seq {
    (0..value).fold(Seq::zero(), |seq, _| seq.next().unwrap())
}

type Journals = HashMap<SubjectId, Vec<RecordedEvent>>;

#[derive(Default)]
pub(crate) struct MemoryStore {
    journals: Mutex<Journals>,
}

impl MemoryStore {
    fn lock(&self) -> Result<MutexGuard<'_, Journals>, StorageError> {
        self.journals.lock().map_err(|_| {
            StorageError::new(String::from("a writer panicked while holding the lock"))
        })
    }
}

#[expect(
    clippy::unused_async_trait_impl,
    reason = "memory has nothing to wait for, and the methods keep the shape of a real store's"
)]
impl Store for MemoryStore {
    async fn insert(&self, subject: &SubjectId, rows: &[RecordedEvent]) -> Result<(), InsertError> {
        let mut journals = self.lock()?;
        let journal = journals.entry(subject.clone()).or_default();

        let actual = journal.last().map_or(Seq::zero(), RecordedEvent::seq);
        if rows.first().map(RecordedEvent::seq) != actual.next() {
            return Err(InsertError::Conflict { actual });
        }

        if let Some(id) = first_saved_id(journal, rows) {
            return Err(InsertError::DuplicatedEventId(id));
        }

        journal.extend_from_slice(rows);
        Ok(())
    }

    async fn read(
        &self,
        subject: &SubjectId,
        after: Seq,
    ) -> Result<Vec<RecordedEvent>, StorageError> {
        let journals = self.lock()?;

        Ok(match journals.get(subject) {
            None => Vec::new(),
            Some(journal) => journal
                .iter()
                .filter(|recorded| recorded.seq() > after)
                .cloned()
                .collect(),
        })
    }
}

fn first_saved_id(journal: &[RecordedEvent], rows: &[RecordedEvent]) -> Option<EventId> {
    let saved: HashSet<EventId> = journal.iter().map(|recorded| recorded.event().id).collect();

    rows.iter()
        .map(|row| row.event().id)
        .find(|id| saved.contains(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(value: u64) -> RecordedEvent {
        RecordedEvent::new(subject(), seq(value), event())
    }

    #[tokio::test]
    async fn saves_rows_that_follow_the_end() {
        let store = MemoryStore::default();
        let rows = vec![row(1), row(2)];

        store.insert(&subject(), &rows).await.unwrap();

        assert_eq!(store.read(&subject(), Seq::zero()).await.unwrap(), rows);
    }

    #[tokio::test]
    async fn rejects_rows_that_leave_a_gap() {
        let store = MemoryStore::default();

        let result = store.insert(&subject(), &[row(2)]).await;

        assert_eq!(
            result,
            Err(InsertError::Conflict {
                actual: Seq::zero()
            })
        );
    }

    #[tokio::test]
    async fn rejects_rows_behind_the_end() {
        let store = MemoryStore::default();
        store.insert(&subject(), &[row(1)]).await.unwrap();

        let result = store.insert(&subject(), &[row(1)]).await;

        assert_eq!(result, Err(InsertError::Conflict { actual: seq(1) }));
    }

    #[tokio::test]
    async fn rejects_an_id_already_saved() {
        let store = MemoryStore::default();
        let first = row(1);
        let again = RecordedEvent::new(subject(), seq(2), first.event().clone());
        store
            .insert(&subject(), std::slice::from_ref(&first))
            .await
            .unwrap();

        let result = store.insert(&subject(), &[again]).await;

        assert_eq!(
            result,
            Err(InsertError::DuplicatedEventId(first.event().id))
        );
    }
}
