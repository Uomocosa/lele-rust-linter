use std::path::Path;

use crate::CompanionGraph;
use crate::MemberUseCache;
use crate::WorkspaceConfig;

const FOREIGN_USER: &str = "<foreign workspace member>";

pub fn add_foreign_users(cache: &MemberUseCache, graph: &mut CompanionGraph, project_root: &Path) {
    let project_root = project_root
        .canonicalize()
        .unwrap_or_else(|_| project_root.to_path_buf());
    if !project_root.is_dir() {
        return;
    }
    let Ok((workspace, workspace_root)) = WorkspaceConfig::find_start(&project_root) else {
        return;
    };
    let Ok(members) = workspace.member_dirs(&workspace_root) else {
        return;
    };
    let own_dir = project_root.as_path();
    let members: Vec<_> = members
        .into_iter()
        .map(|member| match member.canonicalize() {
            Ok(canonical) => canonical,
            Err(_) => member,
        })
        .collect();
    if !members.iter().any(|member| member.as_path() == own_dir) {
        return;
    }
    for member in members {
        if member.as_path() == own_dir {
            continue;
        }
        for name in cache.used_names_in(&member) {
            if graph.defined.contains(&name) {
                graph
                    .users_of
                    .entry(name)
                    .or_default()
                    .insert(String::from(FOREIGN_USER));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::collections::BTreeSet;

    use super::add_foreign_users;
    use crate::CompanionGraph;
    use crate::MemberUseCache;

    #[test]
    fn test_usage() {
        let root = tempfile::tempdir().unwrap();
        let own = root.path().join("own");
        let other = root.path().join("other");
        std::fs::create_dir_all(own.join("src")).unwrap();
        std::fs::create_dir_all(other.join("src")).unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[workspace]\nmembers = [\"own\", \"other\"]\n",
        )
        .unwrap();
        std::fs::write(
            other.join("src/consumer.rs"),
            "pub struct Consumer { part: Part }",
        )
        .unwrap();
        let mut graph = CompanionGraph {
            users_of: BTreeMap::new(),
            non_type_users_of: BTreeMap::new(),
            defined: BTreeSet::from([String::from("Part")]),
        };
        add_foreign_users(&MemberUseCache::default(), &mut graph, &own);
        assert!(graph.users_of["Part"].contains("<foreign workspace member>"));
    }

    #[test]
    fn relative_member_path_counts_foreign_users() {
        let root = tempfile::tempdir().unwrap();
        let own = root.path().join("own");
        let other = root.path().join("other");
        std::fs::create_dir_all(own.join("src")).unwrap();
        std::fs::create_dir_all(other.join("src")).unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[workspace]\nmembers = [\"own\", \"other\"]\n",
        )
        .unwrap();
        std::fs::write(
            other.join("src/consumer.rs"),
            "pub struct Consumer { part: Part }",
        )
        .unwrap();
        let cwd = std::env::current_dir().unwrap();
        let mut relative = std::path::PathBuf::new();
        for _ in 1..cwd.components().count() {
            relative.push("..");
        }
        relative.push(
            root.path()
                .strip_prefix(cwd.ancestors().last().unwrap())
                .unwrap(),
        );
        relative.push("own");
        let mut graph = CompanionGraph {
            users_of: BTreeMap::new(),
            non_type_users_of: BTreeMap::new(),
            defined: BTreeSet::from([String::from("Part")]),
        };
        add_foreign_users(&MemberUseCache::default(), &mut graph, &relative);
        assert!(graph.users_of["Part"].contains("<foreign workspace member>"));
    }

    #[test]
    fn workspace_non_member_keeps_the_single_crate_graph() {
        let root = tempfile::tempdir().unwrap();
        let listed = root.path().join("listed");
        let outsider = root.path().join("outsider");
        std::fs::create_dir_all(listed.join("src")).unwrap();
        std::fs::create_dir_all(outsider.join("src")).unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[workspace]\nmembers = [\"listed\"]\n",
        )
        .unwrap();
        std::fs::write(
            listed.join("src/consumer.rs"),
            "pub struct Consumer { part: Part }",
        )
        .unwrap();
        let mut graph = CompanionGraph {
            users_of: BTreeMap::new(),
            non_type_users_of: BTreeMap::new(),
            defined: BTreeSet::from([String::from("Part")]),
        };
        add_foreign_users(&MemberUseCache::default(), &mut graph, &outsider);
        assert!(graph.users_of.is_empty());
    }

    #[test]
    fn no_workspace_keeps_the_single_crate_graph() {
        let root = tempfile::tempdir().unwrap();
        let crate_dir = root.path().join("standalone");
        std::fs::create_dir_all(crate_dir.join("src")).unwrap();
        std::fs::write(
            crate_dir.join("lele.toml"),
            "[package]\ninherit_all = true\n",
        )
        .unwrap();
        let mut graph = CompanionGraph {
            users_of: BTreeMap::new(),
            non_type_users_of: BTreeMap::new(),
            defined: BTreeSet::from([String::from("Part")]),
        };
        add_foreign_users(&MemberUseCache::default(), &mut graph, &crate_dir);
        assert!(graph.users_of.is_empty());
    }
}
