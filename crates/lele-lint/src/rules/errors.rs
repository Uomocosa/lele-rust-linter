use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;
use std::collections::HashSet;

#[path = "errors/__basic__/mod.rs"]
mod basic;
pub(crate) mod caught_error_scan;
pub(crate) mod stringified_error_visitor;
pub(crate) use basic::structs::StringifiedErrorHit;
pub(crate) use caught_error_scan::CaughtErrorScan;
pub(crate) use stringified_error_visitor::StringifiedErrorVisitor;

pub struct Errors;

#[lele_rule(
    code = "LELECORE019",
    name = "errors",
    category = Types,
    summary = "A caught error is never stored as text in the crate's own error enum (`map_err`, `impl From`, or a helper taking `…Error`): keep it as a `#[source]`/`#[from]` field. An `#[error(\"…\")]` message does not print its own source (the `#[from]`/`#[source]`/`source` field); use `#[error(transparent)]` to forward it instead.",
    why = "Text throws away the error's type, its `source()` chain and `?` conversions; callers can only print it, never match or inspect it. Error reporters walk the `source()` chain and print every cause, so a message that also prints the source shows it twice. A binary reports `error: cause: cause…` by walking `source()` once, at the top.",
    fix = "Keep the caught error as a typed field: `#[from] source: io::Error` or `#[source]`, instead of `.to_string()` or `format!`. Remove the source field (`{0}`, `{source}`) from the `#[error(\"…\")]` text, or use `#[error(transparent)]` to forward it.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for Errors {
    #[atomic_delegate(Errors, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

impl Errors {
    pub(crate) fn names_an_error_type(ty: &syn::Type) -> bool {
        match ty {
            syn::Type::Reference(reference) => Self::names_an_error_type(&reference.elem),
            syn::Type::Path(path) => path
                .path
                .segments
                .last()
                .is_some_and(|segment| segment.ident.to_string().ends_with("Error")),
            _ => false,
        }
    }
    pub(crate) fn last_ident(ty: &syn::Type) -> Option<String> {
        match ty {
            syn::Type::Path(path) => path
                .path
                .segments
                .last()
                .map(|segment| segment.ident.to_string()),
            _ => None,
        }
    }
}

#[atomic_delegates]
impl Errors {
    pub(crate) fn own_error_enums(project: &Project) -> HashSet<String> {}
    pub(crate) fn mentions_name(tokens: proc_macro2::TokenStream, name: &str) -> bool {}
    pub(crate) fn source_field_name(fields: &syn::Fields) -> Option<String> {}
    pub(crate) fn message_prints_field(message: &syn::Attribute, field: &str) -> bool {}
    pub(crate) fn error_message_omits_source_rule_check(
        &self,
        project: &Project,
    ) -> Vec<RuleViolation> {
    }
}

// no test_usage necessary
