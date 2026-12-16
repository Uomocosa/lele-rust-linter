use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;
use std::collections::HashMap;
use std::collections::HashSet;

pub struct NoTrivialAccessors;

#[lele_rule(
    code = "LELE014",
    name = "no_trivial_accessors",
    category = Types,
    summary = "No getters or setters that only read or write a public field, including through `Ok(..)`/`Some(..)` or a plain conversion (`.clone()`, `.as_str()`, ...).",
    why = "The field is already public; an accessor adds a second name for the same thing.",
    fix = "Delete the getter or setter and make callers read or write the public field directly.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for NoTrivialAccessors {
    #[atomic_delegate(NoTrivialAccessors, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[atomic_delegates]
impl NoTrivialAccessors {
    pub(crate) fn vis_to_string(vis: &syn::Visibility) -> Option<String> {}
    pub(crate) fn filtered_stmts(block: &syn::Block) -> Vec<&syn::Stmt> {}
    pub(crate) fn is_ok_or_some(call: &syn::ExprCall) -> bool {}
    pub(crate) fn collect_vis_fields(file: &syn::File) -> HashMap<String, String> {}
    pub(crate) fn is_builder(method: &syn::ImplItemFn) -> bool {}
    pub(crate) fn is_log_macro(stmt: &syn::Stmt) -> bool {}
    pub(crate) fn is_trivial_accessor(
        method: &syn::ImplItemFn,
        pub_fields: &HashSet<String>,
    ) -> Option<String> {
    }
    pub(crate) fn is_trivial_setter(
        method: &syn::ImplItemFn,
        pub_fields: &HashSet<String>,
    ) -> Option<String> {
    }
    pub(crate) fn extract_assign_field(
        assign: &syn::ExprAssign,
        sig: &syn::Signature,
        pub_fields: &HashSet<String>,
    ) -> Option<String> {
    }
    pub(crate) fn extract_self_field(
        expr: &syn::Expr,
        pub_fields: &HashSet<String>,
    ) -> Option<String> {
    }
    pub(crate) fn is_plain_conversion(call: &syn::ExprMethodCall) -> bool {}
    pub(crate) fn is_self_ref(expr: &syn::Expr) -> bool {}
}

// no test_usage necessary
