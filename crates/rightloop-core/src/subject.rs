/// Names whose journal an event belongs to: a person, account or conversation.
///
/// The app supplies it from its own ids. It is 1 to 256 visible ASCII characters,
/// so it is safe in logs, URLs and database keys, and ids that look the same are the same.
#[derive(Debug, PartialEq, Clone, Eq, Hash)]
pub struct SubjectId(String);

/// Why text is not a valid [`SubjectId`].
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum SubjectIdError {
    /// The app passed no id, which usually means it lost track of whose work this is.
    #[error("subject id is empty")]
    Empty,
    /// The app's own ids can be longer than the limit. A hash of the id, such as SHA-256 in hex,
    /// fits and stays unique.
    #[error("subject id is longer than 256 bytes")]
    TooLong,
    /// Ids are kept to visible ASCII so they are safe in logs and ids that look the same are the
    /// same. An app with other ids can encode them, such as in hex or base64url.
    #[error("subject id has a character other than visible ASCII")]
    InvalidCharacter,
}

const MAX_SUBJECT_ID_LEN: usize = 256;

impl SubjectId {
    /// Checks `text` and wraps it.
    ///
    /// # Errors
    ///
    /// Returns an error when `text` is empty, longer than 256 bytes,
    /// or has a character other than visible ASCII.
    ///
    /// # Examples
    ///
    /// ```
    /// use rightloop_core::SubjectId;
    ///
    /// assert!(SubjectId::new(String::from("conversation-17")).is_ok());
    /// assert!(SubjectId::new(String::from("user 1")).is_err());
    /// ```
    pub fn new(text: String) -> Result<SubjectId, SubjectIdError> {
        if text.is_empty() {
            return Err(SubjectIdError::Empty);
        }

        if text.len() > MAX_SUBJECT_ID_LEN {
            return Err(SubjectIdError::TooLong);
        }

        if !text.chars().all(|c| c.is_ascii_graphic()) {
            return Err(SubjectIdError::InvalidCharacter);
        }

        Ok(SubjectId(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_a_space() {
        let result = SubjectId::new(String::from("user 1"));
        assert_eq!(result, Err(SubjectIdError::InvalidCharacter));
    }

    #[test]
    fn accepts_a_normal_id() {
        let result = SubjectId::new(String::from("conversation-17"));
        assert_eq!(result, Ok(SubjectId(String::from("conversation-17"))));
    }

    #[test]
    fn rejects_empty() {
        let result = SubjectId::new(String::new());
        assert_eq!(result, Err(SubjectIdError::Empty));
    }

    #[test]
    fn rejects_a_newline() {
        let result = SubjectId::new(String::from("user\n1"));
        assert_eq!(result, Err(SubjectIdError::InvalidCharacter));
    }

    #[test]
    fn accepts_exactly_256_characters() {
        let result = SubjectId::new("a".repeat(256));
        assert_eq!(result, Ok(SubjectId("a".repeat(256))));
    }

    #[test]
    fn errors_say_what_is_wrong() {
        assert_eq!(SubjectIdError::Empty.to_string(), "subject id is empty");
        assert_eq!(
            SubjectIdError::TooLong.to_string(),
            "subject id is longer than 256 bytes"
        );
        assert_eq!(
            SubjectIdError::InvalidCharacter.to_string(),
            "subject id has a character other than visible ASCII"
        );
    }

    #[test]
    fn rejects_257_characters() {
        let result = SubjectId::new("a".repeat(257));
        assert_eq!(result, Err(SubjectIdError::TooLong));
    }
}
