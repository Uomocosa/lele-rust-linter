use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

pub fn normalize_path(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => match normalized.components().next_back() {
                Some(Component::Normal(_)) => {
                    normalized.pop();
                }
                _ => normalized.push(component.as_os_str()),
            },
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::normalize_path;

    #[test]
    fn test_usage() {
        assert_eq!(
            normalize_path(Path::new("dir/./lele.toml")),
            Path::new("dir/lele.toml")
        );
        assert_eq!(
            normalize_path(Path::new("./lele.toml")),
            Path::new("lele.toml")
        );
        assert_eq!(
            normalize_path(Path::new("dir/sub/../lele.toml")),
            Path::new("dir/lele.toml")
        );
        assert_eq!(
            normalize_path(Path::new("a/../../lele.toml")),
            Path::new("../lele.toml")
        );
        assert_eq!(
            normalize_path(Path::new("../lele.toml")),
            Path::new("../lele.toml")
        );
    }
}
