use std::path::Path;

use crate::ConfigFormat;
use crate::Error;
use crate::IsChanged;

pub fn format_file(path: &Path, check: bool) -> Result<IsChanged, Error> {
    let original = std::fs::read_to_string(path)?;
    let formatted = ConfigFormat::format_text(&original)?;
    let is_changed = IsChanged(formatted != original);
    if !check && *is_changed {
        std::fs::write(path, &formatted)?;
    }
    Ok(is_changed)
}

#[cfg(test)]
mod tests {
    use super::format_file;
    use crate::IsChanged;

    const UNORDERED: &str =
        "[honesty]\nrequire_honest = true\n\n[lele.project]\nexclude = [\"target\"]\n";

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, UNORDERED).unwrap();

        let first = format_file(&path, false).unwrap();
        assert_eq!(first, IsChanged(true));
        let rewritten = std::fs::read_to_string(&path).unwrap();
        assert!(
            rewritten.find("[lele.project]").unwrap() < rewritten.find("[honesty]").unwrap(),
            "{rewritten}"
        );

        let second = format_file(&path, false).unwrap();
        assert_eq!(second, IsChanged(false));
    }

    #[test]
    fn check_mode_does_not_write() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, UNORDERED).unwrap();

        let is_changed = format_file(&path, true).unwrap();
        assert_eq!(is_changed, IsChanged(true));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), UNORDERED);
    }
}
