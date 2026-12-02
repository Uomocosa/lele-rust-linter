use crate::rules;
use lele_snake_case::traits::ToLeleSnakeCase;

pub fn is_companion_item(
    primary: &rules::atomic_file::PubItem,
    extra: &rules::atomic_file::PubItem,
    file_stem: &str,
) -> bool {
    let primary_named = primary.name.to_snake_case() == file_stem;
    let extra_named = extra.name.to_snake_case() == file_stem;
    let is_macro = |item: &rules::atomic_file::PubItem| {
        matches!(item.kind, rules::atomic_file::PubItemKind::Macro)
    };
    let is_type = |item: &rules::atomic_file::PubItem| {
        matches!(
            item.kind,
            rules::atomic_file::PubItemKind::Struct | rules::atomic_file::PubItemKind::Enum
        )
    };
    primary_named
        && extra_named
        && ((is_macro(primary) && is_type(extra)) || (is_type(primary) && is_macro(extra)))
}

#[cfg(test)]
mod tests {
    use super::is_companion_item;
    use crate::rules;
    use crate::rules::atomic_file::PubItemKind;

    #[test]
    fn test_usage() {
        let macro_item = rules::atomic_file::PubItem {
            name: "game_id".to_string(),
            kind: PubItemKind::Macro,
        };
        let type_item = rules::atomic_file::PubItem {
            name: "GameId".to_string(),
            kind: PubItemKind::Struct,
        };
        let fn_item = rules::atomic_file::PubItem {
            name: "translate_restrictions".to_string(),
            kind: PubItemKind::Fn,
        };

        assert!(is_companion_item(&macro_item, &type_item, "game_id"));
        assert!(is_companion_item(&type_item, &macro_item, "game_id"));
        assert!(!is_companion_item(&macro_item, &fn_item, "game_id"));
        assert!(!is_companion_item(&macro_item, &type_item, "other"));
    }
}
