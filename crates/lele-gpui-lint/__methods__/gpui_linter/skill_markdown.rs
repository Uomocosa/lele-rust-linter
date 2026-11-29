use std::fmt::Write;

use lele_lint::Linter;

use crate::gpui_linter::GpuiLinter;

const FRONTMATTER: &str = r"---
name: gpui-ui-preview
description: Use when a GPUI file defines a production Render/RenderOnce view and needs a headless PNG/MP4 preview. Covers the lele_gpui_lint rules (@@CODES@@), the provisional GpuiScene + run(&Config) runner API, and how to write a preview that shows what the file defines.
---

";

const BODY: &str = r"# GPUI UI previews

Every production `impl Render` / `impl RenderOnce` must ship a preview test. `lele-gpui-lint`
checks the names and shapes of those tests; the rules below are generated from the linter, so
they cannot drift from it.

The preview runner crate `lele-gpui-preview` is provisional — it is not finished yet. Its API is
`GpuiScene + run(&Config)`: describe the view, its labelled states and an optional timeline in a
`GpuiScene`, then call `run(&scene, &Config { .. })`. Until the runner exists the rules check
preview names and attributes only: they do not render anything.

## Which preview do I need?

- a render type constructed in production -> a `*_ui_png_preview`
- that render type also animates (`with_animation`, `Animation`, `request_animation_frame`,
  `Timer::after`, `cx.spawn` plus a timer) -> a `*_ui_mp4_preview` as well
- a render type whose style depends on state -> the PNG preview must build at least two states
- every `*_ui_png_preview` / `*_ui_mp4_preview` fn -> a plain `#[test]`, zero args, non-async

Previews are plain `#[test]`s: do not `#[ignore]` them.

## What makes a sensible preview

- **Render the file's own type, never a copy.** Construct the actual `Render`/`RenderOnce` type
  defined in the file being previewed, so a change to the real view changes the image. A
  hand-written stand-in can satisfy the rule while showing nothing about the code under review.
- **Centre component previews.** A component rendered without a parent piles into the top-left
  corner and overlaps other previews. Wrap it in the runner's centering helper so the image shows
  the component rather than the corner.
- **One state per style branch, with a label saying what it shows.** When `render` picks a style
  from state, give every branch its own state and name the state after the condition it
  demonstrates (`selected`, `idle`), not `state 1`, `state 2`.
- **The MP4 covers the animation from start to end.** Drive the timeline across the whole motion,
  from the initial frame to the settled frame, so the clip shows the change rather than a static
  hold.

## Run commands

```bash
cargo run --quiet -p lele-gpui-lint -- --rule-list
cargo run --quiet -p lele-gpui-lint -- --explain LELEGPUI001
cargo run --quiet -p lele-gpui-lint -- crates/lele-gpui-lint
```

## Rules

";

pub fn skill_markdown(linter: &GpuiLinter) -> String {
    let rules = &linter.rules;
    let codes: Vec<&str> = rules.iter().map(|rule| rule.code()).collect();
    let mut out = FRONTMATTER.replace("@@CODES@@", &codes.join("/"));
    out.push_str(BODY);
    for rule in rules {
        out.push_str(&Linter::render_rule(rule.as_ref()));
        let _ = writeln!(out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::skill_markdown;
    use crate::gpui_linter::GpuiLinter;

    #[test]
    fn test_usage() {
        let text = skill_markdown(&GpuiLinter::default());
        assert!(text.starts_with("---"));
        assert!(text.contains("name: gpui-ui-preview"));
        assert!(text.contains("What makes a sensible preview"));
        assert!(text.contains("GpuiScene + run(&Config)"));
        assert!(text.contains("provisional"));
        for rule in GpuiLinter::default().rules.iter() {
            assert!(
                text.contains(&format!("### {} `{}`", rule.code(), rule.name())),
                "skill is missing the section for {}",
                rule.name()
            );
        }
    }
}
