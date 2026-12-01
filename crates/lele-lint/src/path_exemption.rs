use crate::Project;
use crate::RuleViolation;

pub struct PathExemption {
    pub code: String,
    pub root: std::path::PathBuf,
    pub reason: String,
    pub replaced_by: Option<String>,
}

impl PathExemption {
    pub(crate) fn matches(&self, violation: &RuleViolation, project: &Project) -> bool {
        let file = Project::lexical_absolute(&violation.file);
        let base = Project::lexical_absolute(&project.config_base());
        violation.code == self.code && file.starts_with(base.join(&self.root))
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::PathExemption;
    use crate::Project;
    use crate::RuleViolation;

    #[test]
    fn test_usage() {
        let project = Project {
            root: PathBuf::from("/crate"),
            ..Project::default()
        };
        let exemption = PathExemption {
            code: String::from("LELE012"),
            root: PathBuf::from("__rules__"),
            reason: String::from("rule sources do not follow the type naming rule"),
            replaced_by: None,
        };
        let under = RuleViolation::from_file(
            PathBuf::from("/crate/__rules__/r.rs"),
            "LELE012",
            String::from("m"),
        );
        let relative = RuleViolation::from_file(
            PathBuf::from("__rules__/r.rs"),
            "LELE012",
            String::from("m"),
        );
        let elsewhere = RuleViolation::from_file(
            PathBuf::from("/crate/src/a.rs"),
            "LELE012",
            String::from("m"),
        );
        let other_code = RuleViolation::from_file(
            PathBuf::from("/crate/__rules__/r.rs"),
            "LELECORE001",
            String::from("m"),
        );
        assert!(exemption.matches(&under, &project));
        let cwd_project = Project {
            root: std::env::current_dir().unwrap(),
            ..Project::default()
        };
        assert!(exemption.matches(&relative, &cwd_project));
        assert!(!exemption.matches(&elsewhere, &project));
        assert!(!exemption.matches(&other_code, &project));
        let via_config_base = Project {
            root: PathBuf::from("/repo/crates/x"),
            config_dir: PathBuf::from("/repo"),
            ..Project::default()
        };
        let via_config = RuleViolation::from_file(
            PathBuf::from("/repo/crates/x/legacy/r.rs"),
            "LELE012",
            String::from("m"),
        );
        let config_exemption = PathExemption {
            code: String::from("LELE012"),
            root: PathBuf::from("crates/x/legacy"),
            reason: String::from("mirror"),
            replaced_by: Some(String::from("test_usage")),
        };
        assert!(config_exemption.matches(&via_config, &via_config_base));
    }

    #[test]
    fn crate_relative_exempt_matches_cwd_relative_violation() {
        let cwd = std::env::current_dir().unwrap();
        let project = Project {
            root: PathBuf::from("crates/demo"),
            config_dir: cwd.join("crates/demo"),
            ..Project::default()
        };
        let exemption = PathExemption {
            code: String::from("LELE012"),
            root: PathBuf::from("src/generated"),
            reason: String::from("generated"),
            replaced_by: None,
        };
        let relative = RuleViolation::from_file(
            PathBuf::from("crates/demo/src/generated/x.rs"),
            "LELE012",
            String::from("probe"),
        );
        assert!(exemption.matches(&relative, &project));
        let absolute = RuleViolation::from_file(
            cwd.join("crates/demo/src/generated/x.rs"),
            "LELE012",
            String::from("probe"),
        );
        assert!(exemption.matches(&absolute, &project));
        let prefixed = PathExemption {
            code: String::from("LELE012"),
            root: PathBuf::from("crates/demo/src/generated"),
            reason: String::from("workspace-root style"),
            replaced_by: None,
        };
        assert!(!prefixed.matches(&relative, &project));
    }
}
