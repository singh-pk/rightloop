mod banned_phrases;
mod broken_links;
mod comment_share;
mod comment_style;
mod decision_format;
mod downward_links;
mod file_length;
mod inline_tests;

use crate::file::{File, Kind};
use crate::violation::Violation;

struct Rule {
    kinds: &'static [Kind],
    check: fn(&File) -> Vec<Violation>,
}

const RULES: [Rule; 8] = [
    Rule {
        kinds: &[Kind::Rust, Kind::Markdown],
        check: banned_phrases::check,
    },
    Rule {
        kinds: &[Kind::Markdown],
        check: broken_links::check,
    },
    Rule {
        kinds: &[Kind::Rust],
        check: comment_share::check,
    },
    Rule {
        kinds: &[Kind::Rust],
        check: comment_style::check,
    },
    Rule {
        kinds: &[Kind::Markdown],
        check: decision_format::check,
    },
    Rule {
        kinds: &[Kind::Markdown],
        check: downward_links::check,
    },
    Rule {
        kinds: &[Kind::Rust, Kind::Markdown],
        check: file_length::check,
    },
    Rule {
        kinds: &[Kind::Rust],
        check: inline_tests::check,
    },
];

pub(crate) fn check(files: &[File]) -> Vec<Violation> {
    files
        .iter()
        .flat_map(|file| {
            RULES
                .iter()
                .filter(|rule| rule.kinds.contains(&file.kind))
                .flat_map(move |rule| (rule.check)(file))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{markdown, rust};

    #[test]
    fn runs_every_rule_on_every_file() {
        let files = [rust("let a = 1; // one"), rust("fn ok() {}")];

        assert_eq!(check(&files).len(), 1);
    }

    #[test]
    fn runs_a_rule_only_on_its_kinds() {
        assert_eq!(check(&[markdown("text // with slashes")]), []);
    }
}
