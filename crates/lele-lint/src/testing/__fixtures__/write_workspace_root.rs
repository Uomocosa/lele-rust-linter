use std::path::Path;

pub(crate) fn write_workspace_root(root: &Path) {
    std::fs::write(
        root.join("lele.toml"),
        "[workspace]\nmembers = [\"crates/*\"]\n",
    )
    .unwrap();
    std::fs::write(root.join("Cargo.toml"), "[workspace]\n").unwrap();
}

#[cfg(test)]
mod tests {
    use super::write_workspace_root;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        write_workspace_root(dir.path());
        assert!(dir.path().join("lele.toml").is_file());
        assert!(dir.path().join("Cargo.toml").is_file());
    }
}
