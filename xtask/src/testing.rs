use std::path::PathBuf;

use crate::file::File;

pub(crate) fn rust(text: &str) -> File {
    File::new(PathBuf::from("sample.rs"), text.to_owned()).unwrap()
}

pub(crate) fn markdown(text: &str) -> File {
    File::new(PathBuf::from("sample.md"), text.to_owned()).unwrap()
}
