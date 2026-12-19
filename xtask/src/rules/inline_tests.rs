use crate::file::{File, Line};
use crate::violation::Violation;

const MESSAGE: &str = "write the tests at the end of the file they test";

pub(super) fn check(file: &File) -> Vec<Violation> {
    file.lines()
        .filter(|&line| declares_tests_elsewhere(line))
        .map(|line| Violation::at_line(file, line, MESSAGE.to_owned()))
        .collect()
}

fn declares_tests_elsewhere(line: Line<'_>) -> bool {
    !line.is_comment() && line.code().trim_end().ends_with("mod tests;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::rust;

    #[test]
    fn rejects_tests_in_another_file() {
        let result = check(&rust("#[cfg(test)]\nmod tests;"));

        assert_eq!(result.len(), 1);
    }

    #[test]
    fn accepts_tests_in_the_same_file() {
        let result = check(&rust("#[cfg(test)]\nmod tests {\n}"));

        assert_eq!(result, []);
    }

    #[test]
    fn ignores_a_comment_that_names_a_tests_file() {
        let result = check(&rust("// mod tests;"));

        assert_eq!(result, []);
    }
}
