use crate::config_format;
use crate::ConfigFormat;
use crate::Error;

pub fn format_text(original: &str) -> Result<String, Error> {
    let (header, body) = match original.strip_prefix(config_format::HEADER) {
        Some(body) => (config_format::HEADER, body),
        None => ("", original),
    };
    let mut doc: toml_edit::DocumentMut = body
        .parse()
        .map_err(|source| Error::FormatParse { source })?;
    ConfigFormat::order_document(&mut doc)?;
    Ok(format!("{header}{doc}"))
}

#[cfg(test)]
mod tests {
    use super::format_text;
    use crate::config_format;
    use crate::Error;

    #[test]
    fn test_usage() {
        let formatted = format_text("[package]\n").unwrap();
        assert!(formatted.contains("[package]"));
    }

    #[test]
    fn block_order() {
        let input = concat!(
            "# LELE001 · Atomic files.\n[rules.lint.atomic_file]\nlevel = \"deny\"\n\n",
            "[honesty]\nrequire_honest = true\n\n",
            "[package]\n\n",
            "[verdigris.lint]\nlevel = \"warn\"\n\n",
            "# LELEBEVY001 · Bevy export.\n[rules.bevy.bevy_export]\nlevel = \"deny\"\n",
        );
        let output = format_text(input).unwrap();
        let package = output.find("[package]").unwrap();
        let honesty = output.find("[honesty]").unwrap();
        let local = output.find("[verdigris.lint]").unwrap();
        let lint_rule = output.find("[rules.lint.atomic_file]").unwrap();
        let bevy_rule = output.find("[rules.bevy.bevy_export]").unwrap();
        assert!(package < honesty, "{output}");
        assert!(honesty < local, "{output}");
        assert!(local < lint_rule, "{output}");
        assert!(lint_rule < bevy_rule, "{output}");
    }

    #[test]
    fn header_preserved() {
        let header = config_format::HEADER;
        let input = format!("{header}[package]\n");
        let output = format_text(&input).unwrap();
        assert!(output.starts_with(header));
    }

    #[test]
    fn comment_and_exemption_stay_attached() {
        let input = concat!(
            "# LELE001 · Atomic files.\n",
            "[rules.lint.atomic_file]\nlevel = \"deny\"\n\n",
            "[[rules.lint.atomic_file.exempt]]\n",
            "path = \"src/legacy\"\nreason = \"mirror\"\n\n",
            "[honesty]\nrequire_honest = true\n",
        );
        let output = format_text(input).unwrap();
        let comment = output.find("# LELE001 · Atomic files.").unwrap();
        let table = output.find("[rules.lint.atomic_file]").unwrap();
        let exempt = output.find("[[rules.lint.atomic_file.exempt]]").unwrap();
        let honesty = output.find("[honesty]").unwrap();
        assert!(comment < table, "{output}");
        assert!(table < exempt, "{output}");
        assert!(honesty < table, "{output}");
    }

    #[test]
    fn boundary_array_before_honesty() {
        let input = concat!(
            "[honesty]\nrequire_honest = true\n\n",
            "[[boundary]]\nname = \"x\"\nwhy = \"y\"\nfolders = [\"src\"]\n",
            "cannot_use = [\"std::fs\"]\n",
        );
        let output = format_text(input).unwrap();
        let boundary = output.find("[[boundary]]").unwrap();
        let honesty = output.find("[honesty]").unwrap();
        assert!(boundary < honesty, "{output}");
    }

    #[test]
    fn adjacent_rule_blocks_have_blank_line() {
        let input = concat!(
            "# LELECORE001 · Atomic files.\n",
            "[rules.lint.atomic_file]\n",
            "# LELE004 · A method file is a private module.\n",
            "[rules.lint.method_file]\n",
        );
        let output = format_text(input).unwrap();
        assert!(
            output.contains(concat!(
                "[rules.lint.atomic_file]\n",
                "\n",
                "# LELE004 · A method file is a private module.\n",
            )),
            "{output}"
        );
        assert!(!output.contains("]\n#"), "{output}");
    }

    #[test]
    fn idempotence() {
        let input = concat!(
            "# LELE001 · Atomic files.\n[rules.lint.atomic_file]\nlevel = \"deny\"\n\n",
            "[honesty]\nrequire_honest = true\n\n",
            "[package]\n",
        );
        let once = format_text(input).unwrap();
        let twice = format_text(&once).unwrap();
        assert_eq!(twice, once);
    }

    #[test]
    fn removed_rule_table_is_preserved() {
        let input = concat!(
            "# LELECORE003 · Removed rule.\n[rules.lint.method_file_co_location]\nworkspace = true\n\n",
            "# LELECORE001 · Atomic files.\n[rules.lint.atomic_file]\nlevel = \"deny\"\n",
        );
        let output = format_text(input).unwrap();
        assert!(
            output.contains("[rules.lint.method_file_co_location]"),
            "{output}"
        );
        assert!(output.contains("workspace = true"), "{output}");
        let atomic = output.find("[rules.lint.atomic_file]").unwrap();
        let removed = output.find("[rules.lint.method_file_co_location]").unwrap();
        assert!(atomic < removed, "{output}");
        assert_eq!(format_text(&output).unwrap(), output);
    }

    #[test]
    fn parse_error() {
        let error = format_text("[package\n").unwrap_err();
        assert!(matches!(error, Error::FormatParse { .. }));
    }

    #[test]
    fn foreign_table_is_preserved() {
        let input = concat!(
            "[workspace]\nmembers = []\n\n",
            "[verdigris.lint]\nlevel = \"deny\"\n",
        );
        let output = format_text(input).unwrap();
        assert!(output.contains("[verdigris.lint]"));
        assert!(output.contains("level = \"deny\""));
        let twice = format_text(&output).unwrap();
        assert_eq!(twice, output);
    }
}
