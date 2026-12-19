use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Rust,
    Markdown,
}

impl Kind {
    pub(crate) fn of(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()? {
            "rs" => Some(Self::Rust),
            "md" => Some(Self::Markdown),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub(crate) struct File {
    pub(crate) path: PathBuf,
    pub(crate) kind: Kind,
    pub(crate) text: String,
}

impl File {
    pub(crate) fn new(path: PathBuf, text: String) -> Option<Self> {
        let kind = Kind::of(&path)?;

        Some(Self { path, kind, text })
    }

    pub(crate) fn lines(&self) -> impl Iterator<Item = Line<'_>> {
        self.text.lines().enumerate().map(|(index, text)| Line {
            number: index + 1,
            text,
        })
    }

    /// Lines meant for people: Markdown outside code blocks, and Rust comments.
    pub(crate) fn prose(&self) -> impl Iterator<Item = Line<'_>> {
        let mut in_code_block = false;

        self.lines().filter(move |line| match self.kind {
            Kind::Rust => line.is_comment(),
            Kind::Markdown if line.text.trim_start().starts_with("```") => {
                in_code_block = !in_code_block;
                false
            }
            Kind::Markdown => !in_code_block,
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Line<'a> {
    pub(crate) number: usize,
    pub(crate) text: &'a str,
}

impl Line<'_> {
    pub(crate) fn is_comment(self) -> bool {
        self.text.trim_start().starts_with("//")
    }

    pub(crate) fn is_doc_comment(self) -> bool {
        let text = self.text.trim_start();

        text.starts_with("//!") || (text.starts_with("///") && !text.starts_with("////"))
    }

    pub(crate) fn is_blank(self) -> bool {
        self.text.trim().is_empty()
    }

    /// The line with the contents of string literals removed.
    pub(crate) fn code(self) -> String {
        let unescaped = self.text.replace("\\\\", "").replace("\\\"", "");

        unescaped
            .split('"')
            .step_by(2)
            .collect::<Vec<_>>()
            .join("\"\"")
    }
}

#[cfg(test)]
pub(crate) fn rust(text: &str) -> File {
    File::new(PathBuf::from("sample.rs"), text.to_owned()).unwrap()
}

#[cfg(test)]
pub(crate) fn markdown(text: &str) -> File {
    File::new(PathBuf::from("sample.md"), text.to_owned()).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_comes_from_the_extension() {
        assert!(File::new(PathBuf::from("a.toml"), String::new()).is_none());
        assert_eq!(rust("").kind, Kind::Rust);
        assert_eq!(markdown("").kind, Kind::Markdown);
    }

    #[test]
    fn lines_are_numbered_from_one() {
        let numbers: Vec<usize> = rust("a\nb").lines().map(|line| line.number).collect();

        assert_eq!(numbers, [1, 2]);
    }

    #[test]
    fn rust_prose_is_its_comments() {
        let file = rust("// note\nlet a = 1;\n    /// doc");
        let prose: Vec<&str> = file.prose().map(|line| line.text).collect();

        assert_eq!(prose, ["// note", "    /// doc"]);
    }

    #[test]
    fn doc_comments_start_with_three_slashes_or_a_bang() {
        let docs: Vec<bool> = rust("/// a\n//! b\n// c\n//// d")
            .lines()
            .map(Line::is_doc_comment)
            .collect();

        assert_eq!(docs, [true, true, false, false]);
    }

    #[test]
    fn markdown_prose_skips_code_blocks() {
        let file = markdown("# Title\n```\ncode\n```\ntext");
        let prose: Vec<&str> = file.prose().map(|line| line.text).collect();

        assert_eq!(prose, ["# Title", "text"]);
    }

    #[test]
    fn code_leaves_out_string_contents() {
        let file = rust("let a = \"x // \\\"y\\\"\"; // c");
        let line = file.lines().next().unwrap();

        assert_eq!(line.code(), "let a = \"\"; // c");
    }

    #[test]
    fn blank_lines_hold_only_whitespace() {
        let blanks = rust("a\n  \n\nb")
            .lines()
            .filter(|line| line.is_blank())
            .count();

        assert_eq!(blanks, 2);
    }
}
