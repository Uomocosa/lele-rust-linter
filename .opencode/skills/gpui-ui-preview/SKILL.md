---
name: gpui-ui-preview
description: Use when a GPUI file defines a production Render/RenderOnce view and needs a headless PNG/MP4 preview. Covers the lele_gpui_lint rules (LELEGPUI001/LELEGPUI002/LELEGPUI003/LELEGPUI004), the provisional GpuiScene + run(&Config) runner API, and how to write a preview that shows what the file defines.
---

# GPUI UI previews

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

### LELEGPUI001 `gpui_render_png`

A render type constructed in production must have a `*_ui_png_preview` test.

**Why:** A view that is never rendered cannot be reviewed; the named preview test is the contract that forces an artifact for every production render type.

**Fix:** Add a `#[test] fn <type_snake>_ui_png_preview()` to the file that defines the render type.

**Bad** (reports LELEGPUI001):

`src/views/board_view.rs`

```rust
pub struct BoardView {
    active: bool,
}

impl Render for BoardView {
    fn render(&self) {
        let _ = self.active;
    }
}

pub fn build_view() -> BoardView {
    BoardView { active: true }
}
```

**Good:**

`src/views/board_view.rs`

```rust
pub struct BoardView {
    active: bool,
}

impl Render for BoardView {
    fn render(&self) {
        let _ = self.active;
    }
}

pub fn build_view() -> BoardView {
    BoardView { active: true }
}

#[cfg(test)]
mod tests {
    #[test]
    fn board_view_ui_png_preview() {}
}
```


### LELEGPUI002 `gpui_animation_mp4`

A render type constructed in production that animates must have a `*_ui_mp4_preview` test.

**Why:** Static frames cannot show motion; an animated render type needs a recorded clip to be reviewable.

**Fix:** Add a `#[test] fn <type_snake>_ui_mp4_preview()` to the file that defines the render type.

**Bad** (reports LELEGPUI002):

`__methods__/animated_banner/render_once_render.rs`

```rust
pub fn render_once_render(view: AnimatedBanner) {
    let _ = view.with_animation(1);
}
```

`src/views/animated_banner.rs`

```rust
use atomic_delegate_macros::atomic_delegates;

pub struct AnimatedBanner {
    duration: u32,
}

#[atomic_delegates]
impl RenderOnce for AnimatedBanner {
    fn render(self) {}
}

pub fn build_banner() -> AnimatedBanner {
    AnimatedBanner { duration: 1 }
}

#[cfg(test)]
mod tests {
    #[test]
    fn animated_banner_ui_png_preview() {}
}
```

**Good:**

`__methods__/animated_banner/render_once_render.rs`

```rust
pub fn render_once_render(view: AnimatedBanner) {
    let _ = view.with_animation(1);
}
```

`src/views/animated_banner.rs`

```rust
use atomic_delegate_macros::atomic_delegates;

pub struct AnimatedBanner {
    duration: u32,
}

#[atomic_delegates]
impl RenderOnce for AnimatedBanner {
    fn render(self) {}
}

pub fn build_banner() -> AnimatedBanner {
    AnimatedBanner { duration: 1 }
}

#[cfg(test)]
mod tests {
    #[test]
    fn animated_banner_ui_png_preview() {}

    #[test]
    fn animated_banner_ui_mp4_preview() {}
}
```


### LELEGPUI003 `gpui_state_preview`

A render type whose style depends on state must have a `*_ui_png_preview` that builds at least two distinct states.

**Why:** One state cannot show a style branch; a preview that renders only one state makes the conditional styling invisible to review.

**Fix:** Make the `*_ui_png_preview` build at least two distinct values of the render type, one per styled state.

**Bad** (reports LELEGPUI003):

`src/views/player_area.rs`

```rust
pub struct PlayerArea {
    is_active: bool,
}

impl Render for PlayerArea {
    fn render(&self) {
        if self.is_active {
            let _ = self.bg(1);
        }
    }
}

pub fn build_player_area() -> PlayerArea {
    PlayerArea { is_active: true }
}

#[cfg(test)]
mod tests {
    #[test]
    fn player_area_ui_png_preview() {
        let _ = PlayerArea { is_active: true };
    }
}
```

**Good:**

`src/views/player_area.rs`

```rust
pub struct PlayerArea {
    is_active: bool,
}

impl Render for PlayerArea {
    fn render(&self) {
        if self.is_active {
            let _ = self.bg(1);
        }
    }
}

pub fn build_player_area() -> PlayerArea {
    PlayerArea { is_active: true }
}

#[cfg(test)]
mod tests {
    #[test]
    fn player_area_ui_png_preview() {
        let _ = PlayerArea { is_active: true };
        let _ = PlayerArea { is_active: false };
    }
}
```


### LELEGPUI004 `gpui_preview_routing`

Every `*_ui_png_preview` and `*_ui_mp4_preview` fn must be a plain, zero-argument `#[test]`.

**Why:** A preview declared with the wrong test attribute or a non-test signature is skipped by the normal test pass, so its rendered output is never checked.

**Fix:** Declare the preview as `#[test] fn <view>_ui_png_preview()` (or `*_ui_mp4_preview()`) with no arguments and no `async`.

**Bad** (reports LELEGPUI004):

`src/views/zone_row.rs`

```rust
pub struct ZoneRow;

impl Render for ZoneRow {
    fn render(&self) {}
}

pub fn build_zone_row() -> ZoneRow {
    ZoneRow
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn zone_row_ui_png_preview() {}

    fn zone_row_ui_mp4_preview() {}
}
```

**Good:**

`src/views/zone_row.rs`

```rust
pub struct ZoneRow;

impl Render for ZoneRow {
    fn render(&self) {}
}

pub fn build_zone_row() -> ZoneRow {
    ZoneRow
}

#[cfg(test)]
mod tests {
    #[test]
    fn zone_row_ui_png_preview() {}
}
```


