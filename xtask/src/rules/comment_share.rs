use crate::file::File;
use crate::violation::Violation;

const MAX_PERCENT: usize = 10;
const ALWAYS_ALLOWED: usize = 3;

pub(super) fn check(file: &File) -> Vec<Violation> {
    let written = file.lines().filter(|line| !line.is_blank()).count();
    let comments = file
        .lines()
        .filter(|line| line.is_comment() && !line.is_doc_comment())
        .count();
    let allowed = ALWAYS_ALLOWED.max(written * MAX_PERCENT / 100);

    if comments <= allowed {
        return Vec::new();
    }

    let message = format!("{comments} comment lines, the limit is {allowed}: let the code speak");

    vec![Violation::in_file(file, message)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file;

    #[test]
    fn allows_a_few_comments_in_a_small_file() {
        assert_eq!(check(&file::rust("// a\n// b\n// c\nfn f() {}")), []);
    }

    #[test]
    fn leaves_doc_comments_out_of_the_count() {
        assert_eq!(
            check(&file::rust("/// a\n/// b\n//! c\n// d\nfn f() {}")),
            []
        );
    }

    #[test]
    fn rejects_a_comment_heavy_file() {
        assert_eq!(
            check(&file::rust("// a\n// b\n// c\n// d\nfn f() {}")).len(),
            1
        );
    }
}
