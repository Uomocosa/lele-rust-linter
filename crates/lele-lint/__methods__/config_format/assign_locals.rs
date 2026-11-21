use crate::ConfigFormat;

pub fn assign_locals(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {
    let mut names: Vec<String> = doc
        .as_table()
        .iter()
        .map(|(name, _)| name.to_owned())
        .filter(|name| name != "lele" && name != "honesty")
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
}
