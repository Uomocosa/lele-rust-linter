use serde::Deserialize;

#[derive(PartialEq, Eq)]
pub enum EntryKind {
    File,
    Directory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Location {
    File,
    Site { line: usize, col: usize },
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Requirement {
    Honest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementKind {
    OneLiner,
    SimpleBlock,
    FewStatements,
    Delegate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Src,
    Methods,
    Examples,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, derive_more::Display)]
pub enum Category {
    #[display("Layout: files and folders")]
    Layout,
    #[display("Delegates: shells and `__methods__/`")]
    Delegates,
    #[display("Imports and re-exports")]
    Imports,
    #[display("Types")]
    Types,
    #[display("Tests")]
    Tests,
    #[display("Style")]
    Style,
    #[display("Crate config")]
    Config,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, derive_more::Display)]
pub(crate) enum ImplItemGroup {
    #[display("`impl Default`")]
    DefaultImpl,
    #[display("constructor")]
    Constructor,
    #[display("trait impl")]
    TraitImpl,
    #[display("`pub` fn")]
    PubFn,
    #[display("`pub(crate)` fn")]
    CrateFn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DunderKind {
    Container,
    Code,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestUsageMode {
    BranchingOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeDunderRole {
    Traits,
    BevySystems,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestingRole {
    Root,
    App,
    Queries,
    Fixtures,
    Fakes,
    Basic,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RuleLevel {
    Deny,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RuleGroup {
    LeleCore,
    Lele,
    LeleTest,
    Bevy,
    BevyTest,
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanonicalBlock {
    Workspace,
    WorkspaceRules,
    WorkspaceHonesty,
    WorkspaceLinter,
    Package,
    Rules,
    CrateFacts,
    Project,
    Honesty,
    Local,
}
