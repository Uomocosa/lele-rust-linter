use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::CompanionGraph;

pub(crate) fn companion_graph(users: &[(&str, &[&str])], tainted: &[&str]) -> CompanionGraph {
    let mut graph = CompanionGraph {
        users_of: BTreeMap::new(),
        non_type_users_of: BTreeMap::new(),
        defined: BTreeSet::new(),
    };
    for (name, members) in users {
        graph.defined.insert((*name).to_owned());
        graph.users_of.insert(
            (*name).to_owned(),
            members.iter().map(|member| (*member).to_owned()).collect(),
        );
    }
    for name in tainted {
        graph.non_type_users_of.insert(
            (*name).to_owned(),
            BTreeSet::from([String::from("helper.rs")]),
        );
    }
    graph
}

#[cfg(test)]
mod tests {
    use super::companion_graph;

    #[test]
    fn test_usage() {
        let graph = companion_graph(&[("Companion", &["Host"])], &[]);
        assert!(graph.defined.contains("Companion"));
        assert!(graph.users_of["Companion"].contains("Host"));
        assert!(graph.non_type_users_of.is_empty());
    }

    #[test]
    fn test_usage_tainted_name_gains_a_non_type_user() {
        let graph = companion_graph(&[("Shared", &["Host"])], &["Shared"]);
        assert_eq!(graph.non_type_users_of["Shared"].len(), 1);
    }
}
