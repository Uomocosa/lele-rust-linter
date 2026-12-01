use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::rule_examples;

pub struct Docs;

impl Docs {
    pub const NAME: &'static str = "docs";
    pub const CODE: &'static str = "LELE046";
    pub const DOC: RuleDoc = RuleDoc {
        category: Category::Style,
        summary: "Every `pub`/`pub(crate)` struct, enum, trait, type alias and const under a `docs` folder has a `///` doc comment.",
        why: "In vocabulary-style folders the public surface is the product; a doc comment states the domain meaning where the item is defined.",
        fix: "Add a `///` doc comment stating what one value of the item is. A `[rules.lint.docs]` entry (`folders`, `level`, no `mode`) lists the folders; `no_comments` allows `///` there.",
        bad: rule_examples!("docs/bad"),
        good: rule_examples!("docs/good"),
    };
}

#[rustfmt::skip]
impl Rule for Docs {
    fn name(&self) -> &'static str { Self::NAME }
    fn code(&self) -> &'static str { Self::CODE }
    fn doc(&self) -> RuleDoc { Self::DOC }
    #[atomic_delegate(Docs, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl Docs {
    pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
        rules.push(Box::new(Docs));
    }
}

#[atomic_delegates]
impl Docs {
    pub(crate) fn missing_doc(item: &syn::Item) -> Option<(usize, &'static str)> {}
}

// no test_usage necessary
