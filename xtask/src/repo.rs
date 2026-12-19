use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::file::{File, Kind};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

pub(crate) fn root() -> &'static Path {
    Path::new(ROOT)
}

/// Every checked file git knows about, tracked or new, skipping ignored ones.
pub(crate) fn files() -> io::Result<Vec<File>> {
    let mut files = Vec::new();

    for path in listed_paths()? {
        let full = root().join(&path);

        if Kind::of(&path).is_some() && full.is_file() {
            files.extend(File::new(path, fs::read_to_string(full)?));
        }
    }

    Ok(files)
}

fn listed_paths() -> io::Result<Vec<PathBuf>> {
    let output = Command::new("git")
        .args([
            "-C",
            ROOT,
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .output()?;

    if !output.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(PathBuf::from)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_its_own_source() {
        let files = files().unwrap();
        let own = files
            .iter()
            .find(|file| file.path.ends_with("xtask/src/repo.rs"));

        assert_eq!(own.map(|file| file.text.contains("fn files")), Some(true));
    }
}
