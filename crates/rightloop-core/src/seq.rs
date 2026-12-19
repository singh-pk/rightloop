/// The position of an event in its subject's journal.
///
/// An empty journal is at [`Seq::zero`], and its first event is at 1.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Seq(u64);

impl Seq {
    /// The position of an empty journal, before its first event.
    #[must_use]
    pub fn zero() -> Self {
        Seq(0)
    }

    /// The position as a number.
    #[must_use]
    pub fn value(&self) -> u64 {
        self.0
    }

    /// The position after this one, or `None` when there is none left.
    pub fn next(&self) -> Option<Seq> {
        self.0.checked_add(1).map(Seq)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_of_zero_is_1() {
        assert_eq!(Seq::zero().next(), Some(Seq(1)));
    }

    #[test]
    fn next_of_max_is_none() {
        assert_eq!(Seq(u64::MAX).next(), None);
    }
}
