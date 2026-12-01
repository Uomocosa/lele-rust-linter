use std::path::Path;

use lele_snake_case::traits::ToLeleSnakeCase;

use crate::rules;
use crate::Origin;
use crate::Project;

pub fn file_has_branching(
    rel_path: &Path,
    file: &syn::File,
    project: &Project,
    origin: Origin,
) -> bool {
    for item in &file.items {
        match item {
            syn::Item::Fn(function) => {
                if rules::test_usage::TestUsage::block_has_branching(&function.block) {
                    return true;
                }
            }
            syn::Item::Impl(block) => {
                for inner in &block.items {
                    if let syn::ImplItem::Fn(method) = inner {
                        if rules::test_usage::TestUsage::block_has_branching(&method.block) {
                            return true;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let Some(primary) =
        rules::test_usage_shape::TestUsageShape::primary_item(file, rel_path, origin)
    else {
        return false;
    };
    let snake = primary.name.as_str().to_snake_case();
    for (path, body) in &project.methods_parsed_files {
        let (_, stripped) = project.split_methods_rel(path);
        if stripped
            .parent()
            .is_some_and(|parent| parent == Path::new(&snake))
        {
            for item in &body.items {
                if let syn::Item::Fn(function) = item {
                    if rules::test_usage::TestUsage::block_has_branching(&function.block) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::file_has_branching;
    use crate::Origin;
    use crate::Project;
    use std::path::Path;
    use std::path::PathBuf;

    #[test]
    fn test_usage() {
        let branching: syn::File = syn::parse_quote! {
            pub struct Guard(pub u32);
            impl Guard {
                pub fn check(&self) -> bool { if self.0 > 0 { true } else { false } }
            }
        };
        assert!(file_has_branching(
            Path::new("guard.rs"),
            &branching,
            &Project::default(),
            Origin::Src
        ));
        let plain: syn::File = syn::parse_quote! {
            pub struct Amount(pub u32);
        };
        assert!(!file_has_branching(
            Path::new("amount.rs"),
            &plain,
            &Project::default(),
            Origin::Src
        ));
    }

    #[test]
    fn test_usage_question_mark_is_branching() {
        let file: syn::File = syn::parse_quote! {
            pub struct Loader;
            impl Loader {
                pub fn load(&self) -> Result<String, std::io::Error> { Ok(std::fs::read_to_string("x")?) }
            }
        };
        assert!(file_has_branching(
            Path::new("loader.rs"),
            &file,
            &Project::default(),
            Origin::Src
        ));
    }

    #[test]
    fn test_usage_methods_body_is_branching() {
        let file: syn::File = syn::parse_quote! {
            pub struct Counter(pub u8);
        };
        let mut project = Project::default();
        project.methods_parsed_files.insert(
            PathBuf::from("counter/increment.rs"),
            syn::parse_quote! {
                pub fn increment(counter: &mut u8) { if *counter < 10 { *counter += 1; } }
            },
        );
        assert!(file_has_branching(
            Path::new("counter.rs"),
            &file,
            &project,
            Origin::Src
        ));
    }

    #[test]
    fn test_usage_plain_methods_body_is_not_branching() {
        let file: syn::File = syn::parse_quote! {
            pub struct Counter(pub u8);
        };
        let mut project = Project::default();
        project.methods_parsed_files.insert(
            PathBuf::from("counter/increment.rs"),
            syn::parse_quote! {
                pub fn increment(counter: &mut u8) { *counter += 1; }
            },
        );
        assert!(!file_has_branching(
            Path::new("counter.rs"),
            &file,
            &project,
            Origin::Src
        ));
    }
}
