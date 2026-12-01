use std::path::Path;

pub(crate) fn write_workspace_member(
    root: &Path,
    dir: &str,
    package: &str,
    depends_on: &[&str],
    extra_cargo: &str,
) {
    let dir_path = root.join(dir);
    std::fs::create_dir_all(&dir_path).unwrap();
    let depends = depends_on
        .iter()
        .map(|name| format!("\"{name}\""))
        .collect::<Vec<_>>()
        .join(", ");
    std::fs::write(
        dir_path.join("lele.toml"),
        format!("[package]\ninherit_all = false\ndepends_on = [{depends}]\n"),
    )
    .unwrap();
    std::fs::write(
        dir_path.join("Cargo.toml"),
        format!("[package]\nname = \"{package}\"\nversion = \"0.1.0\"\n{extra_cargo}"),
    )
    .unwrap();
}

#[cfg(test)]
mod tests {
    use super::write_workspace_member;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        write_workspace_member(dir.path(), "crates/demo", "demo", &["other"], "");
        let lele = std::fs::read_to_string(dir.path().join("crates/demo/lele.toml")).unwrap();
        assert!(lele.contains("depends_on = [\"other\"]"));
        let cargo = std::fs::read_to_string(dir.path().join("crates/demo/Cargo.toml")).unwrap();
        assert!(cargo.contains("name = \"demo\""));
    }
}
