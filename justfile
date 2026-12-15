set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

# Toolchain: rust-toolchain.toml (rustup provisions it).
# Extra dev tools: cargo-nextest (`cargo install cargo-nextest`),
# lele-function-taxonomy (`cargo install --path ../lele-rust-function-taxonomy`).

# --- checks ---------------------------------------------------------------
build:
    cargo build --all-targets --all-features

clippy:
    cargo clippy --all-targets --all-features -- -D warnings

fmt:
    cargo fmt -- --check
    cargo run --quiet -p lele-lint --bin lele-fmt -- --check --config lele.toml

test:
    cargo nextest run --all-targets --all-features

# --- lele lint (one root lele.toml, one pass per crate) --------------------
lint:
    cargo run --quiet -p lele-lint -- --check --config lele.toml crates/lele-lint
    cargo run --quiet -p lele-lint -- --check --config lele.toml crates/lele-bevy-lint
    cargo run --quiet -p lele-lint -- --check --config lele.toml crates/lele-gpui-lint
    cargo run --quiet -p lele-lint -- --check --config lele.toml crates/lele-snake-case
    cargo run --quiet -p lele-lint -- --check --config lele.toml crates/atomic-delegate-macros
    cargo run --quiet -p lele-lint -- --check --config lele.toml crates/rule-examples-macro
    cargo run --quiet -p lele-lint -- --config lele.toml crates/lele-lint
    cargo run --quiet -p lele-lint -- --config lele.toml crates/lele-bevy-lint
    cargo run --quiet -p lele-lint -- --config lele.toml crates/lele-gpui-lint
    cargo run --quiet -p lele-lint -- --config lele.toml crates/lele-snake-case
    cargo run --quiet -p lele-lint -- --config lele.toml crates/atomic-delegate-macros
    cargo run --quiet -p lele-lint -- --config lele.toml crates/rule-examples-macro

# honesty half of every `require = "honest"` boundary (rustc MIR)
taxonomy:
    lele-function-taxonomy --manifest-path ./Cargo.toml

sync-methods:
    cargo run --quiet -p lele-lint -- --sync-methods crates/lele-lint
    cargo run --quiet -p lele-lint -- --sync-methods crates/lele-bevy-lint
    cargo run --quiet -p lele-lint -- --sync-methods crates/lele-gpui-lint

# regenerate RULES.md / SKILL.md (the rules_md / skill_md tests fail while stale)
docs: skill
    cargo run --quiet -p lele-lint -- --rules-md > crates/lele-lint/RULES.md
    cargo run --quiet -p lele-bevy-lint -- --emit rules-md > crates/lele-bevy-lint/RULES.md
    cargo run --quiet -p lele-bevy-lint -- --emit skill-md > .opencode/skills/bevy-ui-preview/SKILL.md
    cargo run --quiet -p lele-gpui-lint -- --emit rules-md > crates/lele-gpui-lint/RULES.md
    cargo run --quiet -p lele-gpui-lint -- --emit skill-md > .opencode/skills/gpui-ui-preview/SKILL.md

# regenerate the lele-lint-rules-rs agent skill (skills/lele-lint-rules-rs/SKILL.md)
skill:
    mkdir -p skills/lele-lint-rules-rs
    cargo run --quiet -p lele-lint -- --skill-md > skills/lele-lint-rules-rs/SKILL.md

# --- tool install (reproducible) ---------------------------------------------
# Install both binaries from this checkout. Use this instead of a bare
# `cargo install --path`, which re-resolves dependencies to the newest
# compatible versions and silently installs a different binary.
install:
    cargo install --locked --force --path crates/lele-lint
    cargo install --locked --force --path crates/lele-bevy-lint
    cargo install --locked --force --path crates/lele-gpui-lint

# Show which binary each tool resolves to and its version. A `<fleet>/bin` shim
# (written by `lele-release setup`) builds the sibling checkout; set
# LELE_USE_INSTALLED=1 to use the installed binary instead.
tools:
    @for tool in lele-lint lele-bevy-lint lele-gpui-lint lele-fmt; do printf '%-24s %s  %s\n' "$tool" "$(command -v "$tool")" "$("$tool" --version)"; done

# --- prek hooks (commit/push gate; tasks above) -------------------------------
setup:
    prek install -t pre-commit -t pre-push -t post-commit -t commit-msg

check:
    prek run --all-files

[doc('commit-msg hook: a commit that changes a real lele.toml must carry a Lele-Config-Request: trailer (the user request it implements).')]
lele-config-guard MSG_FILE:
    #!/usr/bin/env bash
    set -euo pipefail
    changed=$(git diff --cached --name-only | grep -E '(^|/)lele\.toml$' | grep -vE '(^|/)(lele-lint-test-crates|rule_examples|interactions|tests/fixtures)/' || true)
    [ -z "$changed" ] && exit 0
    echo "lele.toml changed in this commit:" >&2
    git diff --cached --stat -- $changed >&2
    git diff --cached -- $changed | grep -E '^[+-][^+-]' | grep -E 'level|reason|exempt|path|replaced_by|\[' >&2 || true
    if ! grep -qE '^Lele-Config-Request: .+' "{{ MSG_FILE }}"; then
        echo "lele.toml changed: add a 'Lele-Config-Request: <what the user asked>' trailer. Agents: only when the user asked for this change in this conversation." >&2
        exit 1
    fi

# --- aggregate -------------------------------------------------------------
ci: build check

# Reject AI attribution trailers in commit messages (commit-msg hook).
no-coauthor MSG_FILE:
    #!/usr/bin/env bash
    set -euo pipefail
    if grep -qiE '^(Co-Authored-By:|.*Generated with \[?Claude)' "{{ MSG_FILE }}"; then
        echo "Commit message has an AI attribution trailer (Co-Authored-By / Generated with). Remove it." >&2
        exit 1
    fi
