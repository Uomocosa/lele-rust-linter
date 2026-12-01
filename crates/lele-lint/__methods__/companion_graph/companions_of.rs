use std::collections::BTreeSet;

use crate::CompanionGraph;

pub fn companions_of(graph: &CompanionGraph, host: &str) -> BTreeSet<String> {
    let mut companions: BTreeSet<String> = BTreeSet::new();
    let mut grown = true;
    while grown {
        grown = false;
        for (name, users) in &graph.users_of {
            if name == host || companions.contains(name) {
                continue;
            }
            if !graph.defined.contains(name) {
                continue;
            }
            if graph.non_type_users_of.contains_key(name) {
                continue;
            }
            let total = users.iter().filter(|user| *user != name).count();
            let allowed = users
                .iter()
                .filter(|user| *user == host || companions.contains(*user))
                .count();
            if total > 0 && allowed == total {
                companions.insert(name.clone());
                grown = true;
            }
        }
    }
    companions
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::companions_of;
    use crate::testing;

    #[test]
    fn test_usage() {
        let graph = testing::companion_graph(&[("Companion", &["Host"])], &[]);
        let found = companions_of(&graph, "Host");
        assert_eq!(found, BTreeSet::from([String::from("Companion")]));
    }

    #[test]
    fn test_usage_chain_reaches_leaf() {
        let graph = testing::companion_graph(&[("Middle", &["Host"]), ("Leaf", &["Middle"])], &[]);
        let found = companions_of(&graph, "Host");
        assert!(found.contains("Middle"));
        assert!(found.contains("Leaf"));
    }

    #[test]
    fn test_usage_shared_type_is_excluded() {
        let graph = testing::companion_graph(&[("Shared", &["Host", "Other"])], &[]);
        assert!(!companions_of(&graph, "Host").contains("Shared"));
    }

    #[test]
    fn test_usage_non_type_use_is_excluded() {
        let graph = testing::companion_graph(&[("Shared", &["Host"])], &["Shared"]);
        assert!(!companions_of(&graph, "Host").contains("Shared"));
    }

    #[test]
    fn test_usage_undefined_name_is_excluded() {
        let mut graph = testing::companion_graph(&[], &[]);
        graph
            .users_of
            .insert(String::from("Vec"), BTreeSet::from([String::from("Host")]));
        assert!(!companions_of(&graph, "Host").contains("Vec"));
    }
}
