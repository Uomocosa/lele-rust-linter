use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;

use lele_bevy_lint::BevyLinter;
use lele_lint::ExampleFile;
use lele_lint::Location;
use lele_lint::Project;
use lele_lint::traits::Rule;

const DEFAULT_CARGO_TOML: &str = r#"[package]
name = "example"
version = "0.1.0"
edition = "2021"

[workspace]
"#;

const DEFAULT_LELE_TOML: &str = "[package]\n";

fn write_file(root: &Path, rel: &str, source: &str) -> Result<(), Box<dyn std::error::Error>> {
    let path = root.join(rel);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, source)?;
    Ok(())
}

fn materialize(root: &Path, files: &[ExampleFile]) -> Result<(), Box<dyn std::error::Error>> {
    write_file(root, "Cargo.toml", DEFAULT_CARGO_TOML)?;
    write_file(root, "lele.toml", DEFAULT_LELE_TOML)?;
    write_file(root, "src/lib.rs", "")?;
    for file in files {
        write_file(root, file.path, file.source)?;
    }
    Ok(())
}

fn lint(files: &[ExampleFile]) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    materialize(dir.path(), files)?;
    let mut project = Project::try_from_start_dir_and_scan_folders(Some(dir.path()), None)?;
    let config = project.load_config().unwrap_or_default();
    project.apply_layout(&config)?;
    let root: PathBuf = dir.path().to_path_buf();
    let mut lines: Vec<String> = BevyLinter::default()
        .rules
        .iter()
        .flat_map(|rule| rule.check(&project))
        .map(|violation| {
            let file = violation
                .file
                .strip_prefix(&root)
                .unwrap_or(&violation.file);
            let line = match violation.location {
                Location::File => 1,
                Location::Site { line, .. } => line,
            };
            format!(
                "{} {}:{} {}",
                violation.code,
                file.display(),
                line,
                violation.message
            )
        })
        .collect();
    lines.sort();
    Ok(lines)
}

fn check_rule(rule: &dyn Rule) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut problems = Vec::new();
    let code = rule.code();
    let doc = rule.doc();
    if doc.summary.is_empty() || doc.why.is_empty() {
        problems.push(format!("{code}: summary and why must not be empty"));
    }
    if doc.bad.is_empty() || doc.good.is_empty() {
        problems.push(format!("{code}: needs at least one bad and one good file"));
        return Ok(problems);
    }
    let bad = lint(doc.bad)?;
    if !bad.iter().any(|line| line.starts_with(code)) {
        problems.push(format!(
            "{code}: bad example does not trigger {code}; got:\n  {}",
            bad.join("\n  ")
        ));
    }
    let good = lint(doc.good)?;
    if !good.is_empty() {
        problems.push(format!(
            "{code}: good example must be clean; got:\n  {}",
            good.join("\n  ")
        ));
    }
    Ok(problems)
}

const CROSS_RULE_ALLOW: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cross_rule_allow.toml");

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CrossRuleAllowFile {
    #[serde(default)]
    allow: Vec<CrossRuleAllowEntry>,
}

#[derive(Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CrossRuleAllowEntry {
    example_of: String,
    flagged_by: String,
    reason: String,
}

fn cross_rule_allow_entries() -> Result<Vec<CrossRuleAllowEntry>, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(CROSS_RULE_ALLOW)?;
    let file: CrossRuleAllowFile = toml::from_str(&text)?;
    Ok(file.allow)
}

fn cross_rule_allow_problems(
    allow: &[CrossRuleAllowEntry],
    rules: &[Box<dyn Rule>],
) -> Vec<String> {
    let known = |code: &str| rules.iter().any(|rule| rule.code() == code);
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for entry in allow {
        if !known(&entry.example_of) {
            problems.push(format!(
                "allowlist: unknown example_of `{}`",
                entry.example_of
            ));
        }
        if !known(&entry.flagged_by) {
            problems.push(format!(
                "allowlist: unknown flagged_by `{}`",
                entry.flagged_by
            ));
        }
        if entry.reason.trim().is_empty() {
            problems.push(format!(
                "allowlist: {} flagged by {} needs a reason",
                entry.example_of, entry.flagged_by
            ));
        }
        if !seen.insert((&entry.example_of, &entry.flagged_by)) {
            problems.push(format!(
                "allowlist: duplicate {} flagged by {}",
                entry.example_of, entry.flagged_by
            ));
        }
    }
    problems
}

fn cross_rule_problems(
    example_code: &str,
    findings: &[String],
    allow: &[CrossRuleAllowEntry],
    rules: &[Box<dyn Rule>],
) -> Vec<String> {
    let mut used = vec![false; allow.len()];
    let mut problems = Vec::new();
    let example_name = rules
        .iter()
        .find(|rule| rule.code() == example_code)
        .map_or(example_code, |rule| rule.name());
    for finding in findings {
        let Some((code, rest)) = finding.split_once(' ') else {
            problems.push(format!("unparseable finding: {finding}"));
            continue;
        };
        let Some((at, message)) = rest.split_once(' ') else {
            problems.push(format!("unparseable finding: {finding}"));
            continue;
        };
        let Some(flagged) = rules.iter().find(|rule| rule.code() == code) else {
            problems.push(format!("unknown finding code `{code}`: {finding}"));
            continue;
        };
        let matching: Vec<usize> = allow
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                entry.example_of == example_code && entry.flagged_by == flagged.code()
            })
            .map(|(index, _)| index)
            .collect();
        let suppressed = !matching.is_empty();
        for index in matching {
            if let Some(slot) = used.get_mut(index) {
                *slot = true;
            }
        }
        if !suppressed {
            problems.push(format!(
                "good example of {example_code} ({example_name}) is flagged by {} ({}): {at} {message}",
                flagged.code(),
                flagged.name()
            ));
        }
    }
    for (entry, is_used) in allow.iter().zip(used) {
        if !is_used {
            problems.push(format!(
                "stale allowlist entry: example_of={} flagged_by={} matches no finding; remove it",
                entry.example_of, entry.flagged_by
            ));
        }
    }
    problems
}

/// Every rule's bad example triggers its own code and its good example lints clean.
#[test]
fn every_rule_example_is_correct() -> Result<(), Box<dyn std::error::Error>> {
    let mut problems = Vec::new();
    let linter = BevyLinter::default();
    for rule in &linter.rules {
        problems.extend(check_rule(rule.as_ref())?);
    }
    if problems.is_empty() {
        return Ok(());
    }
    Err(problems.join("\n").into())
}

/// Every rule's GOOD example is linted with every rule of this linter enabled:
/// a finding from any rule is a cross-rule conflict unless explicitly allowlisted.
#[test]
fn good_examples_have_no_cross_rule_conflicts() -> Result<(), Box<dyn std::error::Error>> {
    let linter = BevyLinter::default();
    let allow = cross_rule_allow_entries()?;
    let mut problems = cross_rule_allow_problems(&allow, &linter.rules);
    for rule in &linter.rules {
        let findings = lint(rule.doc().good)?;
        problems.extend(cross_rule_problems(
            rule.code(),
            &findings,
            &allow,
            &linter.rules,
        ));
    }
    problems.sort();
    problems.dedup();
    if problems.is_empty() {
        return Ok(());
    }
    Err(problems.join("\n").into())
}

#[test]
fn cross_rule_allowlist_suppresses_and_detects_stale_entries() {
    let linter = BevyLinter::default();
    let rules = &linter.rules;
    let example_code = rules.first().expect("rules exist").code().to_owned();
    let flagged_code = rules.get(1).expect("two rules exist").code().to_owned();
    let entry = CrossRuleAllowEntry {
        example_of: example_code.clone(),
        flagged_by: flagged_code.clone(),
        reason: String::from("synthetic probe entry"),
    };
    let finding = vec![format!("{flagged_code} src/x.rs:3 synthetic finding")];
    let suppressed =
        cross_rule_problems(&example_code, &finding, std::slice::from_ref(&entry), rules);
    assert!(suppressed.is_empty(), "{suppressed:?}");
    let conflict = cross_rule_problems(&example_code, &finding, &[], rules);
    assert!(
        conflict.iter().any(|problem| problem
            .starts_with(&format!("good example of {example_code} ("))
            && problem.contains(&format!("is flagged by {flagged_code} ("))
            && problem.contains("synthetic finding")),
        "{conflict:?}"
    );
    let stale = cross_rule_problems(&example_code, &[], std::slice::from_ref(&entry), rules);
    assert!(
        stale
            .iter()
            .any(|problem| problem.starts_with("stale allowlist entry")),
        "{stale:?}"
    );
}

/// Every rule file is registered in `BevyLinter`, and codes are unique.
#[test]
fn every_rule_file_is_registered() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/rules");
    let mut files = BTreeSet::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if stem != "mod" {
            files.insert(stem.to_string());
        }
    }
    let linter = BevyLinter::default();
    let rules = &linter.rules;
    let names: BTreeSet<String> = rules.iter().map(|c| c.name().to_string()).collect();
    let codes: BTreeSet<&str> = rules.iter().map(|c| c.code()).collect();
    if files != names {
        return Err(format!("rule files {files:?} != registered {names:?}").into());
    }
    if codes.len() != rules.len() {
        return Err("duplicate rule codes".into());
    }
    Ok(())
}

/// Codes are `LELEBEVY001..N` and `LELEBEVYTEST001..M` contiguous, each in
/// the `bevy` namespace, in registration order.
#[test]
fn codes_are_contiguous_in_registration_order() {
    let mut bevy_next: u32 = 1;
    let mut test_next: u32 = 1;
    for rule in BevyLinter::default().rules.iter() {
        assert_eq!(rule.namespace(), "bevy", "{}", rule.name());
        let code = rule.code();
        if let Some(suffix) = code.strip_prefix("LELEBEVYTEST") {
            assert_eq!(suffix, format!("{test_next:03}"), "{}", rule.name());
            test_next += 1;
        } else {
            assert_eq!(code, format!("LELEBEVY{bevy_next:03}"), "{}", rule.name());
            bevy_next += 1;
        }
    }
}
