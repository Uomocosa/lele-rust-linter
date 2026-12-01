use derive_more::Deref;
use derive_more::DerefMut;

use crate::ItemMarker;
use syn::spanned::Spanned;
use syn::visit::Visit;

#[derive(Default, Deref, DerefMut)]
pub(crate) struct TestAttrVisitor(pub(crate) Option<usize>);

impl<'ast> Visit<'ast> for TestAttrVisitor {
    fn visit_attribute(&mut self, attr: &'ast syn::Attribute) {
        if self.is_none() {
            let marker = ItemMarker(attr);
            if marker.is_test() || marker.is_cfg_test() {
                **self = Some(attr.span().start().line);
            }
        }
        syn::visit::visit_attribute(self, attr);
    }
}

// no test_usage necessary
