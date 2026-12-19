use std::io::{self, Write};

use crate::violation::Violation;

pub(crate) fn write(out: &mut impl Write, violations: &[Violation]) -> io::Result<()> {
    for violation in violations {
        writeln!(out, "{violation}")?;
    }

    if !violations.is_empty() {
        writeln!(out, "rule violations: {}", violations.len())?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::rust;

    fn written(violations: &[Violation]) -> String {
        let mut out = Vec::new();
        write(&mut out, violations).unwrap();

        String::from_utf8(out).unwrap()
    }

    #[test]
    fn writes_nothing_when_clean() {
        assert_eq!(written(&[]), "");
    }

    #[test]
    fn writes_each_violation_then_the_count() {
        let violation = Violation::in_file(&rust(""), "bad".to_owned());

        assert_eq!(
            written(&[violation]),
            "sample.rs: bad\nrule violations: 1\n"
        );
    }
}
