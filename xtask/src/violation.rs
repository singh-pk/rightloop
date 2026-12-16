use std::fmt;
use std::path::PathBuf;

use crate::file::{File, Line};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Violation {
    path: PathBuf,
    line: Option<usize>,
    message: String,
}

impl Violation {
    pub(crate) fn in_file(file: &File, message: String) -> Self {
        Self {
            path: file.path.clone(),
            line: None,
            message,
        }
    }

    pub(crate) fn at_line(file: &File, line: Line<'_>, message: String) -> Self {
        Self {
            line: Some(line.number),
            ..Self::in_file(file, message)
        }
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = self.path.display();

        match self.line {
            Some(line) => write!(formatter, "{path}:{line}: {}", self.message),
            None => write!(formatter, "{path}: {}", self.message),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file;

    #[test]
    fn shows_the_line_when_there_is_one() {
        let file = file::rust("a\nb");
        let line = file.lines().nth(1).unwrap();

        let shown = Violation::at_line(&file, line, "bad".to_owned()).to_string();

        assert_eq!(shown, "sample.rs:2: bad");
    }

    #[test]
    fn shows_only_the_path_for_a_whole_file() {
        let shown = Violation::in_file(&file::rust(""), "bad".to_owned()).to_string();

        assert_eq!(shown, "sample.rs: bad");
    }
}
