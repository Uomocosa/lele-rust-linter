use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;

pub struct Constructors;

#[lele_rule(
    code = "LELE036",
    name = "constructors",
    category = Types,
    summary = "An associated fn that builds `Self` (or `Result<Self, _>`) from exactly one argument is a conversion: write it as `impl From<A> for Self` (`TryFrom<A>` when fallible). `new`, `Option<Self>`, trait impls and fns taking a `Self` argument (merges) are exempt. `async fn`, `const fn` and fns whose argument is generic (`impl Trait` or a type parameter) cannot be written as a trait impl and are exempt. Types with two or more one-argument builders sharing one argument type are named constructors (for example `Duration::from_secs` / `from_millis`), not conversions, and are exempt. An associated fn with two or more arguments and no `self` that returns `Self` is named `from_*`; one returning `Result<Self, _>` or `Option<Self>` is named `try_from_*`. `impl Default` and real constructors are never `#[rustfmt::skip]`.",
    why = "A conversion has one standard name in Rust; `Reading::from(x)` and `x.into()` work everywhere, while `Reading::from_sensor(x)` has to be looked up. A named argument type says what the number or string means at the call site (this avoids primitive obsession). Every constructor reads the same way at the call site: `from_` says it builds the type, `try_` says it can fail. Constructors list every field; rustfmt keeps them one field per line so diffs stay readable.",
    fix = "Replace the one-argument builder with `impl From<A> for <Type>` (`impl TryFrom<A>` if it returns `Result`) and update callers to `Type::from(a)` or `a.into()`. When the argument is a bare primitive (`usize`, `&str`, `String`, ...), wrap it in a named newtype first and convert from that: `Deck::from(deck::Capacity(52))`, not `Deck::from(52)`. Rename the constructor to `from_<what>` when it returns `Self`, or `try_from_<what>` when it returns `Result<Self, _>` or `Option<Self>`. Move `impl Default` and real constructors out of the `#[rustfmt::skip]` block into an impl block without the attribute.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for Constructors {
    #[atomic_delegate(Constructors, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl Constructors {
    pub(crate) fn is_exempt_from_conversion(sig: &syn::Signature) -> bool { sig.asyncness.is_some() || sig.constness.is_some() || Self::has_generic_argument(sig) }
}

#[atomic_delegates]
impl Constructors {
    pub(crate) fn takes_self_typed_argument(sig: &syn::Signature, self_name: &str) -> bool {}
    pub(crate) fn is_self(ty: &syn::Type, self_name: &str) -> bool {}
    pub(crate) fn advice(sig: &syn::Signature, self_name: &str, shape: &str) -> Option<String> {}
    pub(crate) fn has_generic_argument(sig: &syn::Signature) -> bool {}
    pub(crate) fn constructed_shape(
        output: &syn::ReturnType,
        self_name: &str,
    ) -> Option<&'static str> {
    }
    pub(crate) fn single_argument_type(sig: &syn::Signature) -> Option<String> {}
    pub(crate) fn constructor_naming_advice(
        sig: &syn::Signature,
        self_name: &str,
        shape: &str,
    ) -> Option<String> {
    }
    pub(crate) fn has_any_real_constructor(impl_block: &syn::ItemImpl) -> bool {}
    pub(crate) fn type_name_string(ty: &syn::Type) -> String {}
    pub(crate) fn is_atomic_delegates(impl_block: &syn::ItemImpl) -> bool {}
    pub(crate) fn constructor_naming_rule_check(&self, project: &Project) -> Vec<RuleViolation> {}
    pub(crate) fn constructor_no_skip_rule_check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
