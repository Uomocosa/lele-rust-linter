use crate::ConfigFormat;

const CRATE_FACT_ORDER: [&str; 8] = [
    "boundary",
    "flat_dir",
    "glob_import",
    "prelude",
    "entry_points",
    "inline_trait_methods",
    "e2e_test_dirs",
    "layout",
];

pub fn assign_crate_facts(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {
    let mut cursor = next;
    for name in CRATE_FACT_ORDER {
        let Some(item) = doc.as_table_mut().get_mut(name) else {
            continue;
        };
        if let Some(table) = item.as_table_mut() {
            cursor = ConfigFormat::assign_block(table, cursor);
        } else if let Some(array) = item.as_array_of_tables_mut() {
            for entry in array.iter_mut() {
                cursor = ConfigFormat::assign_block(entry, cursor);
            }
        }
    }
    cursor
}

#[cfg(test)]
mod tests {
    use super::assign_crate_facts;

    #[test]
    fn test_usage() {
        let mut doc: toml_edit::DocumentMut = concat!(
            "[[flat_dir]]\npath = \"src/rules\"\nreason = \"one file per rule\"\n\n",
            "[[boundary]]\nname = \"headless\"\nwhy = \"pure\"\nfolders = [\"src\"]\n",
        )
        .parse()
        .unwrap();
        let next = assign_crate_facts(&mut doc, 0);
        assert!(next > 0);
        let rendered = doc.to_string();
        let boundary = rendered.find("[[boundary]]").unwrap();
        let flat_dir = rendered.find("[[flat_dir]]").unwrap();
        assert!(boundary < flat_dir, "{rendered}");
    }

    #[test]
    fn missing_facts_leave_cursor() {
        let mut doc: toml_edit::DocumentMut = "[package]\n".parse().unwrap();
        assert_eq!(assign_crate_facts(&mut doc, 2), 2);
    }
}
