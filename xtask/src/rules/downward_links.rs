use std::ffi::OsStr;
use std::path::Path;

use crate::file::File;
use crate::link;
use crate::violation::Violation;

const FOLDER: &str = "docs";
const INDEX: &str = "docs/README.md";

/// From the base up. A doc links only to docs in lower layers, or earlier in its own layer.
const LAYERS: [&str; 5] = [
    "docs/concepts.md",
    "docs/decisions",
    "docs/architecture.md",
    "docs/clients.md",
    "docs/product.md",
];

pub(super) fn check(file: &File) -> Vec<Violation> {
    if !file.path.starts_with(FOLDER) || file.path == Path::new(INDEX) {
        return Vec::new();
    }

    let Some(from) = rank(&file.path) else {
        let message = "the doc has no layer: add it to LAYERS in xtask".to_owned();
        return vec![Violation::in_file(file, message)];
    };

    link::local_links(file)
        .into_iter()
        .filter(|(_, to)| to != &file.path && rank(to).is_some_and(|to| to >= from))
        .map(|(line, to)| {
            let message = format!("links up to {}: docs link only downward", to.display());
            Violation::at_line(file, line, message)
        })
        .collect()
}

/// A doc's layer, then its file name, which orders decisions by number.
fn rank(path: &Path) -> Option<(usize, &OsStr)> {
    let layer = LAYERS.iter().position(|layer| path.starts_with(layer))?;

    Some((layer, path.file_name()?))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn doc(path: &str, text: &str) -> File {
        File::new(PathBuf::from(path), text.to_owned()).unwrap()
    }

    #[test]
    fn accepts_links_down_the_layers() {
        let file = doc(
            "docs/product.md",
            "[a](concepts.md) [b](decisions/0001-a.md)",
        );

        assert_eq!(check(&file), []);
    }

    #[test]
    fn rejects_links_up_the_layers() {
        let file = doc("docs/architecture.md", "[a](product.md)\n[b](clients.md)");

        assert_eq!(check(&file).len(), 2);
    }

    #[test]
    fn decisions_link_only_to_earlier_decisions() {
        let file = doc(
            "docs/decisions/0002-b.md",
            "[a](0001-a.md) [b](0003-c.md) [c](../concepts.md)",
        );

        assert_eq!(check(&file).len(), 1);
    }

    #[test]
    fn accepts_links_within_the_same_doc() {
        assert_eq!(check(&doc("docs/clients.md", "[a](clients.md#go)")), []);
    }

    #[test]
    fn ignores_the_index_and_files_outside_the_docs() {
        assert_eq!(check(&doc(INDEX, "[a](product.md)")), []);
        assert_eq!(check(&doc("README.md", "[a](docs/product.md)")), []);
        assert_eq!(check(&doc("docs/concepts.md", "[a](../AGENTS.md)")), []);
    }

    #[test]
    fn rejects_a_doc_with_no_layer() {
        assert_eq!(check(&doc("docs/other.md", "")).len(), 1);
    }
}
