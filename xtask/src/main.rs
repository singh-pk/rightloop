//! Checks the repo rules that the linters cannot express, and reports every violation.

mod file;
mod link;
mod repo;
mod report;
mod rules;
mod violation;

use std::io;
use std::process::ExitCode;

fn main() -> io::Result<ExitCode> {
    let violations = rules::check(&repo::files()?);

    report::write(&mut io::stderr(), &violations)?;

    if violations.is_empty() {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::FAILURE)
    }
}
