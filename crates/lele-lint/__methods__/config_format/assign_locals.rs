use crate::ConfigFormat;

const NON_LOCAL_TOP_LEVEL: [&str; 13] = [
    "lele",
    "honesty",
    "workspace",
    "package",
    "rules",
    "boundary",
    "flat_dir",
    "glob_import",
    "prelude",
    "entry_points",
    "inline_trait_methods",
    "e2e_test_dirs",
    "layout",
];

pub fn assign_locals(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {
    let mut names: Vec<String> = doc
        .as_table()
        .iter()
        .map(|(name, _)| name.to_owned())
        .filter(|name| !NON_LOCAL_TOP_LEVEL.contains(&name.as_str()))
        .collect();
    names.sort();
    let mut cursor = next;
    for name in names {
        cursor = ConfigFormat::assign_named(doc, &name, cursor);
    }
    cursor
}

#[cfg(test)]
mod tests {
    use super::assign_locals;

    #[test]
    fn test_usage() {
        let mut doc: toml_edit::DocumentMut = "[verdigris.lint]\nlevel = \"warn\"\n\n[honesty]\nrequire_honest = true\n\n[lele.project]\nexclude = [\"target\"]\n\n[acme.lint]\nlevel = \"deny\"\n"
            .parse()
            .unwrap();
        let next = assign_locals(&mut doc, 2);
        assert_eq!(next, 6);
        let rendered = doc.to_string();
        let acme = rendered.find("[acme.lint]").unwrap();
        let verdigris = rendered.find("[verdigris.lint]").unwrap();
        assert!(acme < verdigris, "{rendered}");
    }

    #[test]
    fn new_schema_tables_are_not_locals() {
        let mut doc: toml_edit::DocumentMut = concat!(
            "[workspace]\nmembers = []\n\n",
            "[package]\ninherit_all = false\n\n",
            "[rules.lint.test_usage]\nlevel = \"deny\"\n\n",
            "[[boundary]]\nname = \"x\"\nwhy = \"y\"\nfolders = [\"src\"]\n\n",
            "[verdigris.lint]\nlevel = \"deny\"\n",
        )
        .parse()
        .unwrap();
        let next = assign_locals(&mut doc, 0);
        assert_eq!(next, 2);
        let rendered = doc.to_string();
        assert!(rendered.find("[verdigris.lint]").unwrap() < rendered.len());
    }
}
