use crate::file::File;
use crate::violation::Violation;

pub(super) fn check(file: &File) -> Vec<Violation> {
    file.lines()
        .filter(|line| !line.is_comment())
        .filter_map(|line| {
            let code = line.code();
            let message = if code.contains("/*") {
                "use // comments"
            } else if code.contains("//") {
                "put the comment on its own line"
            } else {
                return None;
            };

            Some(Violation::at_line(file, line, message.to_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file;

    #[test]
    fn rejects_a_comment_after_code() {
        assert_eq!(check(&file::rust("let a = 1;//one")).len(), 1);
    }

    #[test]
    fn rejects_block_comments() {
        assert_eq!(check(&file::rust("/* one */\nlet a = 1;")).len(), 1);
    }

    #[test]
    fn accepts_comments_on_their_own_line() {
        assert_eq!(check(&file::rust("// one\nlet a = 1;")), []);
    }

    #[test]
    fn ignores_slashes_inside_strings() {
        assert_eq!(check(&file::rust("let a = \"https://x /* y */\";")), []);
    }
}
