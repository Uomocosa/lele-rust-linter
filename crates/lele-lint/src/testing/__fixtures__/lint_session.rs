use crate::LintSession;

pub(crate) fn lint_session() -> LintSession {
    LintSession {
        binary: "lele_lint",
    }
}

#[cfg(test)]
mod tests {
    use super::lint_session;

    #[test]
    fn test_usage() {
        assert_eq!(lint_session().binary, "lele_lint");
    }
}
