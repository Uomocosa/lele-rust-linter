use std::collections::BTreeMap;
use std::collections::BTreeSet;

pub fn find_depends_cycle(graph: &BTreeMap<String, Vec<String>>) -> Option<Vec<String>> {
    let sorted = |node: &str| {
        let mut neighbors: Vec<&str> = graph
            .get(node)
            .map(|names| names.iter().map(String::as_str).collect())
            .unwrap_or_default();
        neighbors.sort_unstable();
        neighbors
    };
    let mut done: BTreeSet<&str> = BTreeSet::new();
    for root in graph.keys() {
        if done.contains(root.as_str()) {
            continue;
        }
        let mut on_path: BTreeSet<&str> = BTreeSet::new();
        let mut path: Vec<&str> = Vec::new();
        on_path.insert(root.as_str());
        path.push(root.as_str());
        let mut stack: Vec<(&str, Vec<&str>)> = vec![(root.as_str(), sorted(root))];
        while let Some((node, mut rest)) = stack.pop() {
            if let Some(neighbor) = rest.pop() {
                stack.push((node, rest));
                if neighbor == node {
                    continue;
                }
                if on_path.contains(neighbor) {
                    let start = path
                        .iter()
                        .position(|name| *name == neighbor)
                        .unwrap_or_default();
                    let mut cycle: Vec<String> = path
                        .iter()
                        .skip(start)
                        .map(|name| (*name).to_owned())
                        .collect();
                    cycle.push(neighbor.to_owned());
                    return Some(cycle);
                }
                if done.contains(neighbor) {
                    continue;
                }
                on_path.insert(neighbor);
                path.push(neighbor);
                stack.push((neighbor, sorted(neighbor)));
            } else {
                on_path.remove(node);
                path.pop();
                done.insert(node);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crate::rules;

    #[test]
    fn test_usage() {
        let graph: BTreeMap<String, Vec<String>> = BTreeMap::from([
            (String::from("a"), vec![String::from("b")]),
            (String::from("b"), vec![String::from("c")]),
            (String::from("c"), vec![String::from("a")]),
        ]);
        let found = rules::dependency_allowlist::DependencyAllowlist::find_depends_cycle(&graph);
        assert_eq!(
            found,
            Some(vec![
                String::from("a"),
                String::from("b"),
                String::from("c"),
                String::from("a"),
            ])
        );
    }

    #[test]
    fn test_usage_acyclic_graph_is_clean() {
        let graph: BTreeMap<String, Vec<String>> = BTreeMap::from([
            (
                String::from("a"),
                vec![String::from("b"), String::from("c")],
            ),
            (String::from("b"), vec![String::from("c")]),
            (String::from("c"), Vec::new()),
        ]);
        let found = rules::dependency_allowlist::DependencyAllowlist::find_depends_cycle(&graph);
        assert_eq!(found, None);
    }

    #[test]
    fn test_usage_self_edge_is_allowed() {
        let graph: BTreeMap<String, Vec<String>> = BTreeMap::from([
            (
                String::from("a"),
                vec![String::from("a"), String::from("b")],
            ),
            (String::from("b"), Vec::new()),
        ]);
        let found = rules::dependency_allowlist::DependencyAllowlist::find_depends_cycle(&graph);
        assert_eq!(found, None);
    }

    #[test]
    fn test_usage_diamond_is_not_a_cycle() {
        let graph: BTreeMap<String, Vec<String>> = BTreeMap::from([
            (
                String::from("a"),
                vec![String::from("b"), String::from("c")],
            ),
            (String::from("b"), vec![String::from("d")]),
            (String::from("c"), vec![String::from("d")]),
            (String::from("d"), Vec::new()),
        ]);
        let found = rules::dependency_allowlist::DependencyAllowlist::find_depends_cycle(&graph);
        assert_eq!(found, None);
    }

    #[test]
    fn test_usage_two_node_cycle_is_found() {
        let graph: BTreeMap<String, Vec<String>> = BTreeMap::from([
            (String::from("a"), vec![String::from("b")]),
            (String::from("b"), vec![String::from("a")]),
            (String::from("c"), Vec::new()),
        ]);
        let found = rules::dependency_allowlist::DependencyAllowlist::find_depends_cycle(&graph);
        assert_eq!(
            found,
            Some(vec![
                String::from("a"),
                String::from("b"),
                String::from("a")
            ])
        );
    }
}
