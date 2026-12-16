use crate::file::File;
use crate::violation::Violation;

/// Phrases that tie text to its history or to unfinished work instead of describing what is.
const PHRASES: [&str; 21] = [
    "todo",
    "fixme",
    "xxx",
    "hack",
    "workaround",
    "legacy",
    "previously",
    "no longer",
    "for now",
    "as discussed",
    "we decided",
    "was changed",
    "renamed from",
    "moved from",
    "this commit",
    "until then",
    "not yet",
    "currently",
    "will be",
    "tbd",
    "adr-",
];

pub(super) fn check(file: &File) -> Vec<Violation> {
    file.prose()
        .flat_map(|line| {
            let text = line.text.to_lowercase();

            PHRASES
                .into_iter()
                .filter(move |phrase| contains_phrase(&text, phrase))
                .map(move |phrase| {
                    let message = format!("\"{phrase}\": describe what is, not its history");
                    Violation::at_line(file, line, message)
                })
        })
        .collect()
}

fn contains_phrase(text: &str, phrase: &str) -> bool {
    text.match_indices(phrase).any(|(start, _)| {
        let before = text.get(..start).and_then(|head| head.chars().next_back());
        let after = text
            .get(start + phrase.len()..)
            .and_then(|tail| tail.chars().next());

        is_boundary(before, phrase.chars().next()) && is_boundary(after, phrase.chars().next_back())
    })
}

/// A neighbour splits words only next to a letter or digit at the phrase's edge.
fn is_boundary(neighbour: Option<char>, edge: Option<char>) -> bool {
    let joins = |character: Option<char>| character.is_some_and(char::is_alphanumeric);

    !(joins(neighbour) && joins(edge))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file;

    #[test]
    fn finds_phrases_in_rust_comments() {
        assert_eq!(check(&file::rust("// Previously this was slow")).len(), 1);
    }

    #[test]
    fn ignores_phrases_in_rust_code() {
        assert_eq!(check(&file::rust("let note = \"previously\";")), []);
    }

    #[test]
    fn finds_phrases_in_markdown() {
        assert_eq!(check(&file::markdown("See ADR-0001.")).len(), 1);
    }

    #[test]
    fn matches_whole_words_only() {
        assert_eq!(check(&file::markdown("A hackathon for todos.")), []);
    }
}
