use crate::CanonicalBlock;
use crate::ConfigFormat;
use crate::Error;

const BLOCK_ORDER: [CanonicalBlock; 4] = [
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
}
