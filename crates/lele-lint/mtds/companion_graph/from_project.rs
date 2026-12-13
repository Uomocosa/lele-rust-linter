use std::collections::BTreeMap;
use std::collections::BTreeSet;

use lele_snake_case::traits::ToLeleSnakeCase;
use syn::visit::Visit;

use crate::common;
use crate::rules;
use crate::CompanionGraph;
use crate::ItemMarker;
use crate::Origin;
use crate::Project;
use crate::TypeUseVisitor;

pub fn from_project(project: &Project) -> CompanionGraph {
    let mut graph = CompanionGraph {
        users_of: BTreeMap::new(),
        non_type_users_of: BTreeMap::new(),
        defined: BTreeSet::new(),
    };
    let mut snake_to_name: BTreeMap<String, String> = BTreeMap::new();
    for (rel_path, file) in &project.parsed_files {
        let Some(stem) = rel_path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        if let Some(name) = common::SourceFile(file).primary_type_name(stem) {
            snake_to_name.insert(name.to_snake_case(), name.clone());
            graph.defined.insert(name);
        }
        let mut declared = Vec::new();
        let mut declared_visitor = rules::trait_impl_co_location::TypeVisitor(&mut declared);
        declared_visitor.visit_file(file);
        graph.defined.extend(declared);
    }
    for name in &graph.defined {
        snake_to_name.insert(name.to_snake_case(), name.clone());
    }
    let unwrapped_type_name = |mut ty: &syn::Type| loop {
        match ty {
            syn::Type::Reference(reference) => ty = &reference.elem,
            syn::Type::Paren(parenthesized) => ty = &parenthesized.elem,
            syn::Type::Group(group) => ty = &group.elem,
            syn::Type::Path(typed) => {
                break typed
                    .path
                    .segments
                    .last()
                    .map(|segment| segment.ident.to_string());
            }
            _ => break None,
        }
    };
    for source in project.content_sources() {
        let enclosing = match source.origin {
            Origin::Src => {
                let stem = source
                    .relative_path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or("");
                common::SourceFile(source.file).primary_type_name(stem)
            }
            Origin::Methods => {
                let snake = source
                    .relative_path
                    .components()
                    .next()
                    .and_then(|component| component.as_os_str().to_str())
                    .map(str::to_owned);
                let folder_host = snake.and_then(|snake| snake_to_name.get(&snake).cloned());
                let delegate_fn = source.file.items.iter().find_map(|item| match item {
                    syn::Item::Fn(item_fn)
                        if !item_fn.attrs.iter().any(|attr| {
                            ItemMarker(attr).is_cfg_test() || ItemMarker(attr).is_test()
                        }) =>
                    {
                        Some(item_fn)
                    }
                    _ => None,
                });
                match delegate_fn {
                    None => folder_host,
                    Some(delegate_fn) => {
                        let return_type_name = match &delegate_fn.sig.output {
                            syn::ReturnType::Type(_, output) => unwrapped_type_name(output),
                            syn::ReturnType::Default => None,
                        };
                        if folder_host.is_some()
                            && folder_host.as_deref() == return_type_name.as_deref()
                        {
                            folder_host
                        } else {
                            let first_param_name = match delegate_fn.sig.inputs.first() {
                                Some(syn::FnArg::Typed(typed)) => unwrapped_type_name(&typed.ty),
                                _ => None,
                            };
                            match first_param_name {
                                Some(first_param_name)
                                    if graph.defined.contains(&first_param_name)
                                        && (folder_host.is_none()
                                            || folder_host.as_deref()
                                                == Some(first_param_name.as_str())) =>
                                {
                                    Some(first_param_name)
                                }
                                _ => None,
                            }
                        }
                    }
                }
            }
            Origin::Examples => None,
        };
        let mut visitor = TypeUseVisitor {
            users_of: &mut graph.users_of,
            non_type_users_of: &mut graph.non_type_users_of,
            enclosing,
            context: source.relative_path.display().to_string(),
            is_inside_use_item: false,
            count_use_items: false,
        };
        visitor.visit_file(source.file);
    }
    graph
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::from_project;
    use crate::testing;
    use crate::Project;

    #[test]
    fn test_usage() {
        let project = testing::parsed_project(
            Project::default(),
            &[
                ("host.rs", "pub struct Host { companion: Companion }"),
                ("companion.rs", "pub struct Companion(pub u8);"),
            ],
        );
        let graph = from_project(&project);
        assert!(graph.users_of["Companion"].contains("Host"));
        assert!(graph.non_type_users_of.is_empty());
    }

    #[test]
    fn test_usage_methods_file_counts_as_owner_use() {
        let mut project =
            testing::parsed_project(Project::default(), &[("host.rs", "pub struct Host;")]);
        project.methods_parsed_files.insert(
            PathBuf::from("host/render.rs"),
            syn::parse_str("pub fn render(host: &Host, companion: Companion) {}").unwrap(),
        );
        let graph = from_project(&project);
        assert!(graph.users_of["Companion"].contains("Host"));
        assert!(!graph.users_of.contains_key("Host"));
    }

    #[test]
    fn test_usage_orphan_methods_file_is_a_non_type_use() {
        let mut project = Project::default();
        project.methods_parsed_files.insert(
            PathBuf::from("ghost/render.rs"),
            syn::parse_str("pub fn render(companion: Companion) {}").unwrap(),
        );
        let graph = from_project(&project);
        assert!(graph.users_of.is_empty());
        assert!(graph.non_type_users_of["Companion"].contains("ghost/render.rs"));
    }

    #[test]
    fn test_usage_methods_file_first_param_host_counts_without_primary_file() {
        let mut project = testing::parsed_project(
            Project::default(),
            &[
                ("builder.rs", "pub struct Builder;\npub struct Host;"),
                ("companion.rs", "pub struct Companion(pub u8);"),
            ],
        );
        project.methods_parsed_files.insert(
            PathBuf::from("host/render.rs"),
            syn::parse_str("pub fn render(host: &Host) -> Companion { Companion(1) }").unwrap(),
        );
        let graph = from_project(&project);
        assert!(graph.users_of["Companion"].contains("Host"));
        assert!(!graph.non_type_users_of.contains_key("Companion"));
    }

    #[test]
    fn test_usage_methods_file_first_param_not_host_is_a_non_type_use() {
        let mut project = testing::parsed_project(
            Project::default(),
            &[
                ("host.rs", "pub struct Host;"),
                ("companion.rs", "pub struct Companion(pub u8);"),
            ],
        );
        project.methods_parsed_files.insert(
            PathBuf::from("host/render.rs"),
            syn::parse_str("pub fn render(level: u8) -> Companion { Companion(level) }").unwrap(),
        );
        let graph = from_project(&project);
        assert!(!graph
            .users_of
            .get("Companion")
            .is_some_and(|users| users.contains("Host")));
        assert!(graph.non_type_users_of["Companion"].contains("host/render.rs"));
    }

    #[test]
    fn test_usage_methods_file_first_param_other_type_is_a_non_type_use() {
        let mut project = testing::parsed_project(
            Project::default(),
            &[
                ("host.rs", "pub struct Host;"),
                ("other.rs", "pub struct Other;"),
                ("companion.rs", "pub struct Companion(pub u8);"),
            ],
        );
        project.methods_parsed_files.insert(
            PathBuf::from("host/render.rs"),
            syn::parse_str("pub fn render(other: &Other) -> Companion { Companion(1) }").unwrap(),
        );
        let graph = from_project(&project);
        assert!(graph.non_type_users_of["Companion"].contains("host/render.rs"));
    }
}
