/// The position of an event in its subject's journal, counted from 1.
///
/// An empty journal ends at [`Seq::zero`], and its first event is at seq 1.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Seq(u64);

impl Seq {
    /// Returns the seq of an empty journal, before its first event.
    #[must_use]
    pub fn zero() -> Self {
        Seq(0)
    }

    /// Returns the seq as a number.
    #[must_use]
    pub fn value(&self) -> u64 {
        self.0
    }

    /// Returns the seq after this one, or `None` if this one is the last.
    pub fn next(&self) -> Option<Seq> {
        self.0.checked_add(1).map(Seq)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_of_zero_is_one() {
        assert_eq!(Seq::zero().next(), Some(Seq(1)));
    }

    #[test]
    fn next_of_the_last_is_none() {
        assert_eq!(Seq(u64::MAX).next(), None);
    }
}
