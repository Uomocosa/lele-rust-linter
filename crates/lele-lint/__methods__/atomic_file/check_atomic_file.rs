use crate::rules;
use crate::Project;
use crate::RuleViolation;
use lele_snake_case::traits::ToLeleSnakeCase;
use std::collections::BTreeSet;
use std::collections::HashSet;
use std::path::Path;

pub fn check_atomic_file(
    file: &syn::File,
    rel_path: &Path,
    project: &Project,
    known_stems: &HashSet<String>,
    companions: Option<&BTreeSet<String>>,
) -> Vec<RuleViolation> {
    let pub_items = rules::atomic_file::AtomicFile::collect_pub_items(file);
    let Some(primary) = pub_items.first() else {
        return Vec::new();
    };
    let file_stem = rel_path.file_stem().and_then(|s| s.to_str()).unwrap_or("");

    let mut violations = rules::atomic_file::AtomicFile::check_filename_match(
        &primary.name,
        file_stem,
        rel_path,
        project,
        known_stems,
    );
    let extras = pub_items.get(1..).unwrap_or(&[]);
    let companions_cover =
        companions.is_some_and(|names| extras.iter().all(|extra| names.contains(&extra.name)));
    if companions_cover {
        violations.extend(rules::atomic_file::AtomicFile::check_fn_file_purity(
            file, file_stem, rel_path, project,
        ));
        return violations;
    }
    for extra in extras {
        let kind = extra.kind.kind_str();
        let message = if kind == "fn" {
            format!(
                "only one public item per file — make `pub fn {}` a method of the type it works on (first argument or return type), with its body in `{}/<type>/{}.rs`",
                extra.name,
                project.methods_root_name(),
                extra.name
            )
        } else {
            format!(
                "only one public item per file — move `pub {kind} {}` to its own `{}.rs`",
                extra.name,
                extra.name.to_snake_case()
            )
        };
        violations.push(RuleViolation::from_file(
            project.absolute_src_path(rel_path),
            rules::atomic_file::AtomicFile::CODE,
            message,
        ));
    }
    violations.extend(rules::atomic_file::AtomicFile::check_fn_file_purity(
        file, file_stem, rel_path, project,
    ));
    violations
}

// no test_usage necessary
