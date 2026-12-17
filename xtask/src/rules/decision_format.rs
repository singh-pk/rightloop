use std::path::Path;

use crate::file::File;
use crate::violation::Violation;

const FOLDER: &str = "docs/decisions";
const SECTIONS: [&str; 4] = [
    "## Context",
    "## Decision",
    "## Consequences",
    "## Alternatives",
];

pub(super) fn check(file: &File) -> Vec<Violation> {
    let Some(stem) = decision_stem(&file.path) else {
        return Vec::new();
    };

    let mut violations = Vec::new();

    if expected_stem(file).as_deref() != Some(stem) {
        let message = "the title must be \"# NNNN. Title\", matching the file name".to_owned();
        violations.push(Violation::in_file(file, message));
    }

    if sections(file) != SECTIONS {
        let message = format!("the sections must be {}", SECTIONS.join(", "));
        violations.push(Violation::in_file(file, message));
    }

    violations
}

/// The file stem of a numbered decision, such as `0001-choose`.
fn decision_stem(path: &Path) -> Option<&str> {
    if path.parent()? != Path::new(FOLDER) {
        return None;
    }

    let stem = path.file_stem()?.to_str()?;
    let (number, _) = stem.split_once('-')?;

    (number.len() == 4 && number.chars().all(|character| character.is_ascii_digit()))
        .then_some(stem)
}

/// The file stem the title asks for: `# 0001. Choose` gives `0001-choose`.
fn expected_stem(file: &File) -> Option<String> {
    let title = file.text.lines().next()?.strip_prefix("# ")?;
    let (number, words) = title.split_once(". ")?;

    Some(format!("{number}-{}", slug(words)))
}

fn slug(words: &str) -> String {
    words
        .to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn sections(file: &File) -> Vec<&str> {
    file.lines()
        .map(|line| line.text)
        .filter(|text| text.starts_with("## "))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    const VALID: &str =
        "# 0001. Choose, well\n\n## Context\n\n## Decision\n\n## Consequences\n\n## Alternatives\n";

    fn decision(name: &str, text: &str) -> File {
        File::new(PathBuf::from(FOLDER).join(name), text.to_owned()).unwrap()
    }

    #[test]
    fn accepts_a_valid_decision() {
        assert_eq!(check(&decision("0001-choose-well.md", VALID)), []);
    }

    #[test]
    fn rejects_a_title_that_differs_from_the_file_name() {
        assert_eq!(check(&decision("0002-choose-well.md", VALID)).len(), 1);
        assert_eq!(check(&decision("0001-pick.md", VALID)).len(), 1);
    }

    #[test]
    fn rejects_missing_or_extra_sections() {
        let text = "# 0001. Choose well\n\n## Context\n\n## Options\n\n## Decision\n";

        assert_eq!(check(&decision("0001-choose-well.md", text)).len(), 1);
    }

    #[test]
    fn rejects_a_decision_without_alternatives() {
        let text = "# 0001. Choose well\n\n## Context\n\n## Decision\n\n## Consequences\n";

        assert_eq!(check(&decision("0001-choose-well.md", text)).len(), 1);
    }

    #[test]
    fn ignores_other_files() {
        assert_eq!(check(&decision("README.md", "# Decisions")), []);
    }
}
