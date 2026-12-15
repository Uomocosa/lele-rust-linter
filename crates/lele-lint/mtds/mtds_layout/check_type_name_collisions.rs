use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::PathBuf;

use lele_snake_case::traits::ToLeleSnakeCase;

use crate::common;
use crate::rules;
use crate::ImplBlock;
use crate::ItemMarker;
use crate::Project;
use crate::RuleViolation;

pub fn check_type_name_collisions(
    project: &Project,
    declared: &BTreeMap<String, common::DeclaredType>,
) -> Vec<RuleViolation> {
    let skipped: BTreeSet<String> = if project.is_multi_root() {
        project
            .collect_type_roots()
            .into_iter()
            .filter(|(_, roots)| roots.len() > 1)
            .map(|(snake, _)| snake)
            .collect()
    } else {
        BTreeSet::new()
    };
    let mut groups: BTreeMap<String, Vec<(PathBuf, String)>> = BTreeMap::new();
    for (rel_path, file) in &project.parsed_files {
        let defined = common::SourceFile(file).defined_type_names();
        let mut shelled: BTreeSet<String> = BTreeSet::new();
        for item in &file.items {
            let syn::Item::Impl(impl_block) = item else {
                continue;
            };
            let Some(self_type) = ImplBlock(impl_block).self_type_last() else {
                continue;
            };
            if !defined.contains(&self_type) {
                continue;
            }
            let block_annotated = impl_block
                .attrs
                .iter()
                .any(|attr| ItemMarker(attr).is_atomic_delegates());
            let has_shell = impl_block.items.iter().any(|impl_item| {
                let syn::ImplItem::Fn(method) = impl_item else {
                    return false;
                };
                block_annotated
                    || method
                        .attrs
                        .iter()
                        .any(|attr| ItemMarker(attr).is_atomic_delegate())
            });
            if has_shell {
                shelled.insert(self_type);
            }
        }
        for type_name in shelled {
            let snake = type_name.to_snake_case();
            if declared.contains_key(&snake) && !skipped.contains(&snake) {
                groups
                    .entry(snake)
                    .or_default()
                    .push((rel_path.clone(), type_name));
            }
        }
    }
    let root = project.methods_root_name();
    let mut violations = Vec::new();
    for (snake, entries) in &groups {
        let distinct_files: BTreeSet<&PathBuf> = entries.iter().map(|(rel, _)| rel).collect();
        if distinct_files.len() < 2 {
            continue;
        }
        for (index, (rel, type_name)) in entries.iter().enumerate() {
            let Some((other_rel, other_name)) = entries
                .iter()
                .enumerate()
                .find(|(i, _)| *i != index)
                .map(|(_, e)| e)
            else {
                continue;
            };
            violations.push(RuleViolation::from_file(
                project.absolute_src_path(rel),
                rules::mtds_layout::MtdsLayout::CODE,
                format!(
                    "type `{type_name}` in `{}` shares the delegate folder `{root}/{snake}/` with `{other_name}` in `{}` — rename one of the types",
                    rel.display(),
                    other_rel.display(),
                ),
            ));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::check_type_name_collisions;
    use crate::Project;

    #[test]
    fn test_usage() {
        let project = Project::default();
        assert!(check_type_name_collisions(&project, &BTreeMap::new()).is_empty());
    }
}
