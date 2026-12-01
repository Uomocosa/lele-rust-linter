use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::rule_examples;

pub struct DependencyAllowlist;

impl DependencyAllowlist {
    pub const NAME: &'static str = "dependency_allowlist";
    pub const CODE: &'static str = "LELE047";
    pub const DOC: RuleDoc = RuleDoc {
        category: Category::Config,
        summary: "`Cargo.toml` path dependencies inside the workspace are all listed in the crate's `depends_on`, and every `depends_on` name is a workspace member; a `workspace = true` path outside the workspace root is external and ignored.",
        why: "A crate's workspace dependencies are its reviewed external surface; `depends_on` is the declared list, so an unlisted path dependency is either a missing declaration or a dependency that should not exist. A `workspace = true` entry whose root `path` resolves outside the workspace root belongs to another workspace and is not part of this surface.",
        fix: "Add the missing member to `[package] depends_on` in the crate's `lele.toml` (its package name or its directory name), or drop the `Cargo.toml` dependency; remove `depends_on` names that match no workspace member. A `workspace = true` dep only counts when its root `path` resolves to a workspace member; outside-root paths need no `depends_on` entry. A `[rules.lint.dependency_allowlist]` entry (`level`, no `mode`/`folders`) turns the check on.",
        bad: rule_examples!("dependency_allowlist/bad"),
        good: rule_examples!("dependency_allowlist/good"),
    };
}

#[rustfmt::skip]
impl Rule for DependencyAllowlist {
    fn name(&self) -> &'static str { Self::NAME }
    fn code(&self) -> &'static str { Self::CODE }
    fn doc(&self) -> RuleDoc { Self::DOC }
    #[atomic_delegate(DependencyAllowlist, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl DependencyAllowlist {
    pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
        rules.push(Box::new(DependencyAllowlist));
    }
}

#[atomic_delegates]
impl DependencyAllowlist {
    pub(crate) fn collect_workspace_deps(
        cargo: &toml::Value,
        workspace_deps: Option<&toml::value::Table>,
        crate_dir: &std::path::Path,
        workspace_root: &std::path::Path,
        member_dirs: &[std::path::PathBuf],
    ) -> Vec<String> {
    }
    pub(crate) fn find_depends_cycle(
        graph: &std::collections::BTreeMap<String, Vec<String>>,
    ) -> Option<Vec<String>> {
    }
}

#[rustfmt::skip]
impl DependencyAllowlist {
    pub(crate) fn canonical_dep_name(name: &str) -> String { name.replace('-', "_") }
}

// no test_usage necessary
