use crate::ConfigFormat;
use crate::Error;

pub fn assign_workspace_rules(
    doc: &mut toml_edit::DocumentMut,
    next: usize,
) -> Result<usize, Error> {
    let Some(rules) = doc
        .as_table_mut()
        .get_mut("workspace")
        .and_then(toml_edit::Item::as_table_mut)
        .and_then(|workspace| workspace.get_mut("rules"))
        .and_then(toml_edit::Item::as_table_mut)
    else {
        return Ok(next);
    };
    ConfigFormat::reorder_rules(rules)?;
    Ok(ConfigFormat::assign_block(rules, next))
}

#[cfg(test)]
mod tests {
    use super::assign_workspace_rules;

    #[test]
    fn test_usage() {
        let mut doc: toml_edit::DocumentMut = concat!(
            "[workspace]\nmembers = []\n\n",
            "# LELEBEVY001 · Bevy export.\n[workspace.rules.bevy.bevy_export]\nlevel = \"deny\"\n\n",
            "# LELE001 · Atomic files.\n[workspace.rules.lint.atomic_file]\nlevel = \"deny\"\n",
        )
        .parse()
        .unwrap();
        let next = assign_workspace_rules(&mut doc, 1).unwrap();
        assert!(next > 1);
        let rendered = doc.to_string();
        let lint = rendered.find("[workspace.rules.lint.atomic_file]").unwrap();
        let bevy = rendered.find("[workspace.rules.bevy.bevy_export]").unwrap();
        assert!(lint < bevy, "{rendered}");
    }

    #[test]
    fn missing_workspace_rules_leaves_cursor() {
        let mut doc: toml_edit::DocumentMut = "[workspace]\n".parse().unwrap();
        assert_eq!(assign_workspace_rules(&mut doc, 3).unwrap(), 3);
    }
}
