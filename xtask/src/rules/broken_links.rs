use std::path::{Path, PathBuf};

use crate::file::File;
use crate::repo;
use crate::violation::Violation;

pub(super) fn check(file: &File) -> Vec<Violation> {
    let folder = repo::root().join(file.path.parent().unwrap_or(Path::new("")));

    file.lines()
        .flat_map(|line| link_targets(line.text).map(move |target| (line, target)))
        .filter(|(_, target)| is_local(target) && !resolve(&folder, target).exists())
        .map(|(line, target)| Violation::at_line(file, line, format!("no file at link {target}")))
        .collect()
}

fn link_targets(text: &str) -> impl Iterator<Item = &str> {
    text.split("](")
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(target, _)| target))
}

fn is_local(target: &str) -> bool {
    !target.contains("://") && !target.starts_with('#') && !target.starts_with("mailto:")
}

/// The file a link points at: without its title or anchor, from the repo root when absolute.
fn resolve(folder: &Path, target: &str) -> PathBuf {
    let path = target.split_whitespace().next().unwrap_or(target);
    let path = path.split_once('#').map_or(path, |(file, _)| file);

    match path.strip_prefix('/') {
        Some(from_root) => repo::root().join(from_root),
        None => folder.join(path),
    }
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
