use std::collections::BTreeSet;

use crate::rules;
use crate::Project;

pub fn local_module_names(project: &Project) -> BTreeSet<String> {
    let mut names: BTreeSet<String> =
        rules::no_stuttered_path::NoStutteredPath::root_module_stems(project)
            .into_iter()
            .collect();
    for rel_path in project.parsed_files.keys() {
        let mut components = rel_path.components();
        let Some(first) = components.next() else {
            continue;
        };
        let is_nested = components.next().is_some();
        if let (true, Some(name)) = (is_nested, first.as_os_str().to_str()) {
            names.insert(name.to_string());
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::local_module_names;
    use crate::testing;
    use crate::Project;

    #[test]
    fn test_usage() {
        let project = testing::parsed_project(
            Project::default(),
            &[
                ("rules/mod.rs", "pub mod value;\n"),
                ("rules/value.rs", "pub struct Value;\n"),
                ("stock.rs", "pub struct Stock;\n"),
            ],
        );
        let names = local_module_names(&project);
        assert!(names.contains("rules"));
        assert!(names.contains("stock"));
        assert!(!names.contains("frogmyr"));
    }
}
