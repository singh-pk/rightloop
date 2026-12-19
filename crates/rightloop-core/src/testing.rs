use crate::{
    event::{Event, EventId},
    seq::Seq,
    subject::SubjectId,
};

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
