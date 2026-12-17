use crate::rules;
use std::collections::HashMap;
use syn::spanned::Spanned;
use syn::visit::Visit;

pub(crate) struct PathCollector {
    pub(crate) aliases: HashMap<String, String>,
    pub(crate) hits: Vec<rules::boundary_imports::PathHit>,
    pub(crate) test_code_depth: usize,
}

impl<'ast> Visit<'ast> for PathCollector {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let raw = path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<_>>()
            .join("::");
        self.hits.push(rules::boundary_imports::PathHit {
            path: rules::boundary_imports::BoundaryImports::expand(&raw, &self.aliases),
            line: path.span().start().line,
            glob: false,
            is_in_test_code: self.test_code_depth > 0,
        });
        syn::visit::visit_path(self, path);
    }

    fn visit_item(&mut self, item: &'ast syn::Item) {
        let has_entered_test_code = rules::boundary_imports::BoundaryImports::enter_test_code(
            &mut self.test_code_depth,
            rules::boundary_imports::BoundaryImports::item_attrs(item),
        );
        syn::visit::visit_item(self, item);
        rules::boundary_imports::BoundaryImports::leave_test_code(
            &mut self.test_code_depth,
            has_entered_test_code,
        );
    }

    fn visit_impl_item(&mut self, item: &'ast syn::ImplItem) {
        let has_entered_test_code = rules::boundary_imports::BoundaryImports::enter_test_code(
            &mut self.test_code_depth,
            rules::boundary_imports::BoundaryImports::impl_item_attrs(item),
        );
        syn::visit::visit_impl_item(self, item);
        rules::boundary_imports::BoundaryImports::leave_test_code(
            &mut self.test_code_depth,
            has_entered_test_code,
        );
    }

    fn visit_trait_item(&mut self, item: &'ast syn::TraitItem) {
        let has_entered_test_code = rules::boundary_imports::BoundaryImports::enter_test_code(
            &mut self.test_code_depth,
            rules::boundary_imports::BoundaryImports::trait_item_attrs(item),
        );
        syn::visit::visit_trait_item(self, item);
        rules::boundary_imports::BoundaryImports::leave_test_code(
            &mut self.test_code_depth,
            has_entered_test_code,
        );
    }

    fn visit_foreign_item(&mut self, item: &'ast syn::ForeignItem) {
        let has_entered_test_code = rules::boundary_imports::BoundaryImports::enter_test_code(
            &mut self.test_code_depth,
            rules::boundary_imports::BoundaryImports::foreign_item_attrs(item),
        );
        syn::visit::visit_foreign_item(self, item);
        rules::boundary_imports::BoundaryImports::leave_test_code(
            &mut self.test_code_depth,
            has_entered_test_code,
        );
    }
}

// no test_usage necessary
