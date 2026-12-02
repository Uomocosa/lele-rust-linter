use crate::CommonArgs;
use crate::ConfigSync;
use crate::Error;
use crate::LintSession;
use crate::Linter;
use crate::Project;

pub fn run_config_check(
    session: &LintSession,
    linter: &Linter,
    args: &CommonArgs,
    project: &Project,
) -> Option<i32> {
    if !args.check {
        return None;
    }
    let paths = match ConfigSync::config_paths(args.config.as_deref(), project) {
        Ok(paths) => paths,
        Err(error) => {
            eprintln!("{}: {}", session.binary, Error::with_causes(&error));
            return Some(1);
        }
    };
    let mut problems = Vec::new();
    let mut texts = Vec::new();
    for path in &paths {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => {
                eprintln!("{}: {}", session.binary, error);
                return Some(1);
            }
        };
        for problem in ConfigSync::check_text(&text, &linter.rules) {
            problems.push(format!("{}: {problem}", path.display()));
        }
        texts.push(text);
    }
    if problems.is_empty() {
        let references: Vec<&str> = texts.iter().map(String::as_str).collect();
        let info = ConfigSync::not_enabled_line(&references, &linter.rules);
        if !info.is_empty() {
            eprintln!("{info}");
        }
        return Some(0);
    }
    for problem in &problems {
        eprintln!("{problem}");
    }
    Some(1)
}

#[cfg(test)]
mod tests {
    use super::run_config_check;
    use crate::config_format;
    use crate::testing;
    use crate::testing::lint_session;
    use crate::Linter;
    use crate::Project;

    #[test]
    fn test_usage() {
        let args = testing::lint_session_args(None, None, None);
        assert_eq!(
            run_config_check(
                &lint_session(),
                &Linter::default(),
                &args,
                &Project::default()
            ),
            None
        );
    }

    #[test]
    fn check_reports_stale_header_without_writing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[lele.project]\n").unwrap();
        let mut args = testing::lint_session_args(None, Some(path.clone()), None);
        args.check = true;
        assert_eq!(
            run_config_check(
                &lint_session(),
                &Linter::default(),
                &args,
                &Project::default()
            ),
            Some(1)
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[lele.project]\n");
    }

    #[test]
    fn check_reports_header_once_for_a_dot_workspace_member() {
        use crate::ConfigSync;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[workspace]\nmembers = [\".\"]\n").unwrap();
        let args = testing::lint_session_args(None, Some(path.clone()), None);
        let paths = ConfigSync::config_paths(args.config.as_deref(), &Project::default()).unwrap();
        assert_eq!(paths, vec![path]);
        let headers: usize = paths
            .iter()
            .map(|path| std::fs::read_to_string(path).unwrap())
            .map(|text| ConfigSync::check_text(&text, &Linter::default().rules))
            .map(|problems| {
                problems
                    .iter()
                    .filter(|problem| problem.contains("stale header"))
                    .count()
            })
            .sum();
        assert_eq!(headers, 1);
    }

    #[test]
    fn check_accepts_the_current_header() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, format!("{}[lele.project]\n", config_format::HEADER)).unwrap();
        let mut args = testing::lint_session_args(None, Some(path), None);
        args.check = true;
        assert_eq!(
            run_config_check(
                &lint_session(),
                &Linter::default(),
                &args,
                &Project::default()
            ),
            Some(0)
        );
    }
}
