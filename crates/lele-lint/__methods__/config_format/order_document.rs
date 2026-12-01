use crate::CanonicalBlock;
use crate::ConfigFormat;
use crate::Error;

const BLOCK_ORDER: [CanonicalBlock; 10] = [
    CanonicalBlock::Workspace,
    CanonicalBlock::WorkspaceRules,
    CanonicalBlock::WorkspaceHonesty,
    CanonicalBlock::WorkspaceLinter,
    CanonicalBlock::Package,
    CanonicalBlock::CrateFacts,
    CanonicalBlock::Project,
    CanonicalBlock::Honesty,
    CanonicalBlock::Local,
    CanonicalBlock::Rules,
];

pub fn order_document(doc: &mut toml_edit::DocumentMut) -> Result<(), Error> {
    let mut next = 0usize;
    for block in BLOCK_ORDER {
        next = ConfigFormat::assign_one_block(doc, block, next)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::order_document;

    #[test]
    fn test_usage() {
        let mut doc: toml_edit::DocumentMut =
            "[honesty]\nlevel = \"deny\"\n[lele.project]\nexclude = [\"target\"]\n"
                .parse()
                .unwrap();
        order_document(&mut doc).unwrap();
        let rendered = doc.to_string();
        let project = rendered.find("[lele.project]").unwrap();
        let honesty = rendered.find("[honesty]").unwrap();
        assert!(project < honesty, "{rendered}");
    }

    #[test]
    fn workspace_blocks_come_first() {
        let mut doc: toml_edit::DocumentMut =
            "[package]\ninherit_all = false\n\n[workspace]\nmembers = []\n"
                .parse()
                .unwrap();
        order_document(&mut doc).unwrap();
        let rendered = doc.to_string();
        let workspace = rendered.find("[workspace]").unwrap();
        let package = rendered.find("[package]").unwrap();
        assert!(workspace < package, "{rendered}");
    }

    #[test]
    fn new_rules_stay_after_crate_facts() {
        let mut doc: toml_edit::DocumentMut =
            "# LELECORE006 · Usage.\n[rules.lint.test_usage]\nlevel = \"deny\"\n\n[[boundary]]\nname = \"x\"\nwhy = \"y\"\nfolders = [\"src\"]\n"
                .parse()
                .unwrap();
        order_document(&mut doc).unwrap();
        let rendered = doc.to_string();
        let boundary = rendered.find("[[boundary]]").unwrap();
        let rules = rendered.find("[rules.lint.test_usage]").unwrap();
        assert!(boundary < rules, "{rendered}");
    }
}
