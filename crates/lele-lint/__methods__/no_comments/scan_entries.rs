use crate::common;
use crate::rules;
use crate::Entry;
use crate::EntryKind;
use crate::Project;
use crate::RawCode;
use crate::RuleViolation;

pub fn scan_entries(entries: &[Entry], project: &Project) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for entry in entries {
        if entry.kind != EntryKind::File {
            continue;
        }
        let is_constants = entry
            .relative_path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name == "constants.rs");
        let in_docs = project.is_in_rule_folders(&project.docs_folders, &entry.relative_path);
        let allows_doc = is_constants || in_docs;
        let Ok(content) = std::fs::read_to_string(&entry.absolute_path) else {
            continue;
        };
        for hit in RawCode(&content).find_comments() {
            if matches!(&hit.kind, common::CommentKind::Line(text) if rules::no_comments::NoComments::is_allowlisted(text))
            {
                continue;
            }
            if allows_doc {
                if let common::CommentKind::Line(text) = &hit.kind {
                    if text.starts_with("///") && !text.starts_with("////") {
                        continue;
                    }
                }
            }
            violations.push(RuleViolation::from_site(
                entry.absolute_path.clone(),
                hit.line,
                0,
                rules::no_comments::NoComments::CODE,
                "comment in `src/`/`__methods__/` — delete it and put its meaning in names, types or the test"
                    .to_string(),
            ));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::scan_entries;
    use crate::Entry;
    use crate::EntryKind;
    use crate::Project;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.rs");
        std::fs::write(&path, "// stray\nfn a() {}\n// no test_usage necessary\n").unwrap();
        let entry = Entry {
            relative_path: PathBuf::from("a.rs"),
            absolute_path: path,
            kind: EntryKind::File,
        };
        let violations = scan_entries(&[entry], &Project::default());
        assert_eq!(violations.len(), 1);
    }

    #[test]
    fn test_usage_doc_comment_in_docs_folder_is_allowed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("count.rs");
        std::fs::write(&path, "/// A counted thing.\nfn a() {}\n").unwrap();
        let entry = Entry {
            relative_path: PathBuf::from("logic/count.rs"),
            absolute_path: path,
            kind: EntryKind::File,
        };
        let project = Project {
            docs_folders: vec![PathBuf::from("src/logic")],
            ..Project::default()
        };
        assert!(scan_entries(&[entry], &project).is_empty());
    }
}
