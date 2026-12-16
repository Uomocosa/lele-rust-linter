use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;

pub struct Docs;

#[lele_rule(
    code = "LELE046",
    name = "docs",
    category = Style,
    summary = "Every `pub`/`pub(crate)` struct, enum, trait, type alias and const under a `docs` folder has a `///` doc comment.",
    why = "In vocabulary-style folders the public surface is the product; a doc comment states the domain meaning where the item is defined.",
    fix = "Add a `///` doc comment stating what one value of the item is. A `[rules.lint.docs]` entry (`folders`, `level`, no `mode`) lists the folders; `no_comments` allows `///` there.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for Docs {
    #[atomic_delegate(Docs, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[atomic_delegates]
impl Docs {
    pub(crate) fn missing_doc(item: &syn::Item) -> Option<(usize, &'static str)> {}
}

// no test_usage necessary
