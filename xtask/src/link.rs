use std::path::{Component, Path, PathBuf};

use crate::file::{File, Line};

/// Every link in a Markdown file to a path in the repository, as a path from the repository root.
pub(crate) fn local_links(file: &File) -> Vec<(Line<'_>, PathBuf)> {
    let folder = file.path.parent().unwrap_or(Path::new(""));

    file.lines()
        .flat_map(|line| targets(line.text).map(move |target| (line, target)))
        .filter(|(_, target)| is_local(target))
        .map(|(line, target)| (line, resolve(folder, target)))
        .collect()
}

fn targets(text: &str) -> impl Iterator<Item = &str> {
    text.split("](")
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(target, _)| target))
}

fn is_local(target: &str) -> bool {
    !target.contains("://") && !target.starts_with('#') && !target.starts_with("mailto:")
}

/// The path a link points at, without its title or anchor.
fn resolve(folder: &Path, target: &str) -> PathBuf {
    let path = target.split_whitespace().next().unwrap_or(target);
    let path = path.split_once('#').map_or(path, |(file, _)| file);

    match path.strip_prefix('/') {
        Some(from_root) => normalize(Path::new(from_root)),
        None => normalize(&folder.join(path)),
    }
}

/// Folds `.` and `..` without touching the file system, so links to missing files still resolve.
fn normalize(path: &Path) -> PathBuf {
    let mut normal = PathBuf::new();

    for component in path.components() {
        match component {
            Component::ParentDir if normal.file_name().is_some() => {
                normal.pop();
            }
            Component::ParentDir => normal.push(".."),
            Component::Normal(part) => normal.push(part),
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }

    normal
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(file_path: &str, text: &str) -> Vec<PathBuf> {
        let file = File::new(PathBuf::from(file_path), text.to_owned()).unwrap();

        local_links(&file)
            .into_iter()
            .map(|(_, path)| path)
            .collect()
    }

    #[test]
    fn resolves_from_the_linking_file() {
        assert_eq!(
            paths("docs/decisions/a.md", "[a](../concepts.md) [b](./b.md)"),
            [
                PathBuf::from("docs/concepts.md"),
                PathBuf::from("docs/decisions/b.md")
            ]
        );
    }

    #[test]
    fn resolves_absolute_paths_from_the_root() {
        assert_eq!(
            paths("docs/a.md", "[a](/AGENTS.md)"),
            [PathBuf::from("AGENTS.md")]
        );
    }

    #[test]
    fn keeps_parents_above_the_root() {
        assert_eq!(
            paths("a.md", "[a](../../b.md)"),
            [PathBuf::from("../../b.md")]
        );
    }

    #[test]
    fn drops_titles_and_anchors() {
        assert_eq!(
            paths("a.md", "[a](b.md \"B\") [c](d.md#part)"),
            [PathBuf::from("b.md"), PathBuf::from("d.md")]
        );
    }

    #[test]
    fn skips_web_anchor_and_mail_links() {
        assert_eq!(
            paths("a.md", "[a](https://a.b) [b](#top) [c](mailto:a@b.c)"),
            Vec::<PathBuf>::new()
        );
    }
}
