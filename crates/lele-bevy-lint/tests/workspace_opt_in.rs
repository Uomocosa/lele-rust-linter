use lele_bevy_lint::BevyLinter;
use lele_lint::Config;
use lele_lint::WorkspaceConfig;

#[test]
fn workspace_true_runs_the_listed_bevy_rule_only() {
    let root = tempfile::tempdir().unwrap();
    let crate_dir = root.path().join("crates").join("demo");
    std::fs::create_dir_all(&crate_dir).unwrap();
    std::fs::write(
        root.path().join("lele.toml"),
        "[workspace]\nmembers = [\"crates/demo\"]\n\
         [workspace.rules.bevy.bevy_ui]\nlevel = \"deny\"\nreason = \"workspace baseline\"\n",
    )
    .unwrap();
    std::fs::write(
        crate_dir.join("lele.toml"),
        "[rules.bevy.bevy_ui]\nworkspace = true\n",
    )
    .unwrap();
    let workspace = WorkspaceConfig::try_from_path(root.path().join("lele.toml")).unwrap();
    let bevy = BevyLinter::default();
    let (config, _) = Config::resolve_for_crate(&bevy, &workspace, &crate_dir).unwrap();
    let mut linter = BevyLinter::default();
    linter.apply_rule_settings(&config).unwrap();
    assert!(
        linter.rules.iter().any(|rule| rule.name() == "bevy_ui"),
        "listed bevy rule runs"
    );
    assert!(
        !linter.rules.iter().any(|rule| rule.name() == "bevy_export"),
        "unlisted bevy rule does not run"
    );
}

#[test]
fn config_without_bevy_rule_tables_runs_no_bevy_rules() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lele.toml");
    std::fs::write(&path, "[lele.project]\n").unwrap();
    let bevy = BevyLinter::default();
    let (config, _) = Config::resolve_standalone(&bevy, path.as_path(), dir.path()).unwrap();
    let mut linter = BevyLinter::default();
    linter.apply_rule_settings(&config).unwrap();
    assert!(
        !bevy.rules.is_empty(),
        "the bevy linter registers rules by default"
    );
    assert_eq!(
        linter.rules.len(),
        0,
        "a config with no bevy tables enables no bevy rule"
    );
}
