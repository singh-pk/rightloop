use crate::file::{File, Kind};
use crate::violation::Violation;

const MAX_RUST_LINES: usize = 300;
const MAX_MARKDOWN_LINES: usize = 150;

pub(super) fn check(file: &File) -> Vec<Violation> {
    let limit = match file.kind {
        Kind::Rust => MAX_RUST_LINES,
        Kind::Markdown => MAX_MARKDOWN_LINES,
    };
    let count = file.lines().count();

    if count <= limit {
        return Vec::new();
    }

    vec![Violation::in_file(
        file,
        format!("{count} lines, the limit is {limit}: split it"),
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file;

    #[test]
    fn accepts_a_file_at_the_limit() {
        assert_eq!(
            check(&file::markdown(&"line\n".repeat(MAX_MARKDOWN_LINES))),
            []
        );
    }

    #[test]
    fn rejects_a_file_over_the_limit() {
        assert_eq!(
            check(&file::rust(&"line\n".repeat(MAX_RUST_LINES + 1))).len(),
            1
        );
    }
}
