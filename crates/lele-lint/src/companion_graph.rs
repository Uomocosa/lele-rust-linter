use std::collections::BTreeMap;
use std::collections::BTreeSet;

use atomic_delegate_macros::atomic_delegates;

use crate::Project;

pub struct CompanionGraph {
    pub users_of: BTreeMap<String, BTreeSet<String>>,
    pub non_type_users_of: BTreeMap<String, BTreeSet<String>>,
    pub defined: BTreeSet<String>,
}

#[atomic_delegates]
impl From<&Project> for CompanionGraph {
    fn from(project: &Project) -> Self {}
}

#[atomic_delegates]
impl CompanionGraph {
    pub fn companions_of(&self, host: &str) -> BTreeSet<String> {}
    pub fn sole_user(&self, name: &str) -> Option<String> {}
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use crate::CompanionGraph;
    use crate::Project;

    #[test]
    fn test_usage() {
        let project = testing::parsed_project(
            Project::default(),
            &[
                ("host.rs", "pub struct Host { companion: Companion }"),
                ("companion.rs", "pub struct Companion(pub u8);"),
            ],
        );
        let graph = CompanionGraph::from(&project);
        assert_eq!(graph.sole_user("Companion"), Some(String::from("Host")));
        assert!(graph.companions_of("Host").contains("Companion"));
    }

    #[test]
    fn test_usage_chain_closes_transitively() {
        let project = testing::parsed_project(
            Project::default(),
            &[
                ("host.rs", "pub struct Host { middle: Middle }"),
                ("middle.rs", "pub struct Middle { leaf: Leaf }"),
                ("leaf.rs", "pub struct Leaf(pub u8);"),
            ],
        );
        let graph = CompanionGraph::from(&project);
        let companions = graph.companions_of("Host");
        assert!(companions.contains("Middle"));
        assert!(companions.contains("Leaf"));
    }

    #[test]
    fn test_usage_second_type_user_breaks_companionship() {
        let project = testing::parsed_project(
            Project::default(),
            &[
                ("host.rs", "pub struct Host { shared: Shared }"),
                ("other.rs", "pub struct Other { shared: Shared }"),
                ("shared.rs", "pub struct Shared(pub u8);"),
            ],
        );
        let graph = CompanionGraph::from(&project);
        assert_eq!(graph.sole_user("Shared"), None);
        assert!(!graph.companions_of("Host").contains("Shared"));
    }

    #[test]
    fn test_usage_free_function_use_disqualifies() {
        let project = testing::parsed_project(
            Project::default(),
            &[
                ("host.rs", "pub struct Host { shared: Shared }"),
                ("helper.rs", "pub fn helper() -> Shared { todo!() }"),
                ("shared.rs", "pub struct Shared(pub u8);"),
            ],
        );
        let graph = CompanionGraph::from(&project);
        assert_eq!(graph.sole_user("Shared"), None);
        assert!(!graph.companions_of("Host").contains("Shared"));
    }
}
