use derive_more::Deref;
use derive_more::DerefMut;
use syn::visit::Visit;

#[derive(Default, Deref, DerefMut)]
pub(crate) struct BranchingFinder(pub(crate) bool);

impl<'ast> Visit<'ast> for BranchingFinder {
    fn visit_expr(&mut self, node: &'ast syn::Expr) {
        if matches!(
            node,
            syn::Expr::If(_)
                | syn::Expr::Match(_)
                | syn::Expr::Try(_)
                | syn::Expr::ForLoop(_)
                | syn::Expr::While(_)
                | syn::Expr::Loop(_)
        ) {
            **self = true;
        }
        syn::visit::visit_expr(self, node);
    }
}

#[cfg(test)]
mod tests {
    use super::BranchingFinder;
    use syn::visit::Visit;

    #[test]
    fn test_usage() {
        let mut finder = BranchingFinder::default();
        let plain: syn::Block = syn::parse_quote! {{ Self { port: 8080 } }};
        finder.visit_block(&plain);
        assert!(!*finder);
        let question: syn::Block = syn::parse_quote! {{ fetch(port)? }};
        finder.visit_block(&question);
        assert!(*finder);
    }

    #[test]
    fn test_usage_loops_are_branching() {
        let mut finder = BranchingFinder::default();
        let looping: syn::Block = syn::parse_quote! {{ for item in items { push(item); } }};
        finder.visit_block(&looping);
        assert!(*finder);
    }

    #[test]
    fn test_usage_closures_are_not_branching() {
        let mut finder = BranchingFinder::default();
        let closure: syn::Block = syn::parse_quote! {{ items.iter().map(|x| x + 1).sum() }};
        finder.visit_block(&closure);
        assert!(!*finder);
    }
}
