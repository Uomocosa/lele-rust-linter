use crate::rules;
use std::collections::HashMap;
use syn::spanned::Spanned;
use syn::visit::Visit;

#[derive(Default)]
pub(crate) struct UseCollector {
    pub(crate) aliases: HashMap<String, String>,
    pub(crate) hits: Vec<rules::boundary_imports::PathHit>,
    pub(crate) test_code_depth: usize,
}

impl<'ast> Visit<'ast> for UseCollector {
    fn visit_item_use(&mut self, node: &'ast syn::ItemUse) {
        let line = node.span().start().line;
        let mut prefix = Vec::new();
        rules::boundary_imports::BoundaryImports::walk_use_tree(
            &node.tree,
            &mut prefix,
            self,
            line,
        );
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
