use crate::CompanionGraph;

pub fn sole_user(graph: &CompanionGraph, name: &str) -> Option<String> {
    if !graph.defined.contains(name) {
        return None;
    }
    if graph.non_type_users_of.contains_key(name) {
        return None;
    }
    let users = graph.users_of.get(name)?;
    let mut distinct = users.iter().filter(|user| *user != name);
    let first = distinct.next()?.clone();
    if distinct.next().is_none() {
        Some(first)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::sole_user;
    use crate::testing;

    #[test]
    fn test_usage() {
        let graph = testing::companion_graph(&[("Companion", &["Host"])], &[]);
        assert_eq!(sole_user(&graph, "Companion"), Some(String::from("Host")));
    }

    #[test]
    fn test_usage_second_user_returns_none() {
        let graph = testing::companion_graph(&[("Shared", &["Host", "Other"])], &[]);
        assert_eq!(sole_user(&graph, "Shared"), None);
    }

    #[test]
    fn test_usage_self_use_does_not_count() {
        let graph = testing::companion_graph(&[("Node", &["Node", "Host"])], &[]);
        assert_eq!(sole_user(&graph, "Node"), Some(String::from("Host")));
    }

    #[test]
    fn test_usage_non_type_use_returns_none() {
        let graph = testing::companion_graph(&[("Shared", &["Host"])], &["Shared"]);
        assert_eq!(sole_user(&graph, "Shared"), None);
    }
}
