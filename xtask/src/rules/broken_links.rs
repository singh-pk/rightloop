use crate::file::File;
use crate::link;
use crate::repo;
use crate::violation::Violation;

pub(super) fn check(file: &File) -> Vec<Violation> {
    link::local_links(file)
        .into_iter()
        .filter(|(_, path)| !repo::root().join(path).exists())
        .map(|(line, path)| {
            Violation::at_line(file, line, format!("no file at link {}", path.display()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file;

    #[test]
    fn accepts_links_to_existing_files() {
        assert_eq!(
            check(&file::markdown("[a](README.md) and [b](AGENTS.md#code)")),
            []
        );
    }

    #[test]
    fn rejects_links_to_missing_files() {
        assert_eq!(check(&file::markdown("[a](missing.md)")).len(), 1);
    }

    #[test]
    fn resolves_titles_and_absolute_paths() {
        assert_eq!(
            check(&file::markdown(
                "[a](README.md \"Read me\") [b](/AGENTS.md)"
            )),
            []
        );
    }

    #[test]
    fn ignores_web_and_anchor_links() {
        assert_eq!(check(&file::markdown("[a](https://a.b/x) [b](#top)")), []);
    }
}
