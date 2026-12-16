use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;
use std::path::Path;

pub struct SingleFieldNewtype;

#[lele_rule(
    code = "LELECORE010",
    name = "single_field_newtype",
    category = Types,
    summary = "A struct with one field is a tuple newtype deriving `Deref`; two or more fields are named.",
    why = "Field count decides the shape, so every single-value wrapper reads the same: `*meters`, never `meters.value`.",
    fix = "Rewrite a one-field struct as `pub struct X(pub T)` with `#[derive(Deref)]` (`derive_more`) and read it as `*x`; give structs with two or more fields named fields.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for SingleFieldNewtype {
    #[atomic_delegate(SingleFieldNewtype, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[atomic_delegates]
impl SingleFieldNewtype {
    pub(crate) fn has_deref_derive(struct_def: &syn::ItemStruct) -> bool {}
    pub(crate) fn check_struct(
        struct_def: &syn::ItemStruct,
        file_path: &Path,
    ) -> Vec<RuleViolation> {
    }
}

// no test_usage necessary
