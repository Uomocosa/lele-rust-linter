use std::collections::BTreeSet;
use std::collections::HashSet;
use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

use lele_lint::ItemMarker;
use lele_lint::Origin;
use lele_lint::ParsedSource;
use lele_snake_case::traits::ToLeleSnakeCase;

use crate::scan;

const STYLE_METHODS: &[&str] = &[
    "bg",
    "opacity",
    "visible",
    "invisible",
    "font_size",
    "w",
    "h",
    "width",
    "height",
    "p",
    "px",
    "py",
    "pt",
    "pb",
    "pl",
    "pr",
    "m",
    "mx",
    "my",
    "mt",
    "mb",
    "ml",
    "mr",
];

const STYLE_METHOD_PREFIXES: &[&str] = &[
    "rounded", "border", "text_", "shadow", "cursor", "size", "justify_", "items_", "gap", "flex",
];

const COLOUR_CONSTRUCTORS: &[&str] = &["rgb", "rgba", "hsl", "hsla"];

pub fn render_surfaces(scan: &scan::GpuiScan<'_>) -> Vec<scan::RenderSurface> {
    fn recursion<'a>(expr: &'a syn::Expr, in_branch: bool, out: &mut Vec<(&'a syn::Expr, bool)>) {
        let push_block =
            |block: &'a syn::Block, branch: bool, out: &mut Vec<(&'a syn::Expr, bool)>| {
                for stmt in &block.stmts {
                    match stmt {
                        syn::Stmt::Expr(expr, _) => out.push((expr, branch)),
                        syn::Stmt::Local(local) => {
                            if let Some(init) = &local.init {
                                out.push((&init.expr, branch));
                            }
                        }
                        _ => {}
                    }
                }
            };
        match expr {
            syn::Expr::Array(node) => out.extend(node.elems.iter().map(|elem| (elem, in_branch))),
            syn::Expr::Assign(node) => {
                out.push((&node.left, in_branch));
                out.push((&node.right, in_branch));
            }
            syn::Expr::Await(node) => out.push((&node.base, in_branch)),
            syn::Expr::Binary(node) => {
                out.push((&node.left, in_branch));
                out.push((&node.right, in_branch));
            }
            syn::Expr::Block(node) => push_block(&node.block, in_branch, out),
            syn::Expr::Break(node) => {
                if let Some(expr) = &node.expr {
                    out.push((expr, in_branch));
                }
            }
            syn::Expr::Call(node) => {
                out.push((&node.func, in_branch));
                out.extend(node.args.iter().map(|arg| (arg, in_branch)));
            }
            syn::Expr::Cast(node) => out.push((&node.expr, in_branch)),
            syn::Expr::Closure(node) => out.push((&node.body, in_branch)),
            syn::Expr::Field(node) => out.push((&node.base, in_branch)),
            syn::Expr::ForLoop(node) => {
                out.push((&node.expr, in_branch));
                push_block(&node.body, in_branch, out);
            }
            syn::Expr::Group(node) => out.push((&node.expr, in_branch)),
            syn::Expr::If(node) => {
                out.push((&node.cond, false));
                push_block(&node.then_branch, true, out);
                if let Some((_, expr)) = &node.else_branch {
                    out.push((expr, true));
                }
            }
            syn::Expr::Index(node) => {
                out.push((&node.expr, in_branch));
                out.push((&node.index, in_branch));
            }
            syn::Expr::Let(node) => out.push((&node.expr, in_branch)),
            syn::Expr::Loop(node) => push_block(&node.body, in_branch, out),
            syn::Expr::Match(node) => {
                out.push((&node.expr, false));
                for arm in &node.arms {
                    if let Some((_, guard)) = &arm.guard {
                        out.push((guard, true));
                    }
                    match arm.body.as_ref() {
                        syn::Expr::Block(block) => push_block(&block.block, true, out),
                        body => out.push((body, true)),
                    }
                }
            }
            syn::Expr::MethodCall(node) => {
                out.push((&node.receiver, in_branch));
                out.extend(node.args.iter().map(|arg| (arg, in_branch)));
            }
            syn::Expr::Paren(node) => out.push((&node.expr, in_branch)),
            syn::Expr::Range(node) => {
                if let Some(start) = &node.start {
                    out.push((start, in_branch));
                }
                if let Some(end) = &node.end {
                    out.push((end, in_branch));
                }
            }
            syn::Expr::Reference(node) => out.push((&node.expr, in_branch)),
            syn::Expr::Repeat(node) => {
                out.push((&node.expr, in_branch));
                out.push((&node.len, in_branch));
            }
            syn::Expr::Return(node) => {
                if let Some(expr) = &node.expr {
                    out.push((expr, in_branch));
                }
            }
            syn::Expr::Struct(node) => {
                out.extend(node.fields.iter().map(|field| (&field.expr, in_branch)));
            }
            syn::Expr::Try(node) => out.push((&node.expr, in_branch)),
            syn::Expr::Tuple(node) => out.extend(node.elems.iter().map(|elem| (elem, in_branch))),
            syn::Expr::Unary(node) => out.push((&node.expr, in_branch)),
            syn::Expr::Unsafe(node) => push_block(&node.block, in_branch, out),
            syn::Expr::While(node) => {
                out.push((&node.cond, in_branch));
                push_block(&node.body, in_branch, out);
            }
            _ => {}
        }
    }

    let path_attr = |attrs: &[syn::Attribute]| -> Option<String> {
        attrs.iter().find_map(|attr| {
            let syn::Meta::NameValue(pair) = &attr.meta else {
                return None;
            };
            if !pair.path.is_ident("path") {
                return None;
            }
            let syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(value),
                ..
            }) = &pair.value
            else {
                return None;
            };
            Some(value.value())
        })
    };

    let normalize = |path: &Path| -> PathBuf {
        let mut out = PathBuf::new();
        for part in path.components() {
            match part {
                Component::ParentDir => {
                    out.pop();
                }
                Component::CurDir => {}
                other => out.push(other),
            }
        }
        out
    };

    let last_segment = |path: &syn::Path| -> String {
        path.segments
            .last()
            .map(|segment| segment.ident.to_string())
            .unwrap_or_default()
    };

    let is_style_method = |method: &str| -> bool {
        STYLE_METHODS.contains(&method)
            || STYLE_METHOD_PREFIXES
                .iter()
                .any(|prefix| method.starts_with(prefix))
    };

    let constructor_type = |path: &syn::Path| -> Option<String> {
        let mut segments = path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string());
        let name = segments.next()?;
        if matches!(segments.next().as_deref(), Some("new" | "from")) && segments.next().is_none() {
            Some(name)
        } else {
            None
        }
    };

    let is_timer_after = |path: &syn::Path| -> bool {
        let mut segments = path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string());
        segments.next().as_deref() == Some("Timer")
            && segments.next().as_deref() == Some("after")
            && segments.next().is_none()
    };

    let mut test_only = HashSet::new();
    for source in scan.sources() {
        for item in &source.file.items {
            let syn::Item::Mod(module) = item else {
                continue;
            };
            if module.content.is_some()
                || !module
                    .attrs
                    .iter()
                    .any(|attr| ItemMarker(attr).is_cfg_test())
            {
                continue;
            }
            let dir = source
                .relative_path
                .parent()
                .unwrap_or_else(|| Path::new(""));
            if let Some(value) = path_attr(&module.attrs) {
                test_only.insert(normalize(&dir.join(value)));
                continue;
            }
            let name = module.ident.to_string();
            let is_mod_rs = source
                .relative_path
                .file_name()
                .is_some_and(|file| file == "mod.rs" || file == "lib.rs" || file == "main.rs");
            let base = if is_mod_rs {
                dir.to_path_buf()
            } else {
                dir.join(source.relative_path.file_stem().unwrap_or_default())
            };
            test_only.insert(normalize(&base.join(format!("{name}.rs"))));
            test_only.insert(normalize(&base.join(&name).join("mod.rs")));
        }
    }

    let mut expansions: Vec<(ParsedSource<'_>, Vec<(&syn::Expr, bool)>)> = Vec::new();
    for source in scan.sources() {
        if test_only.contains(source.relative_path) {
            continue;
        }
        let mut items: Vec<&syn::Item> = source.file.items.iter().collect();
        let mut pending: Vec<(&syn::Expr, bool)> = Vec::new();
        while let Some(item) = items.pop() {
            match item {
                syn::Item::Fn(function) => {
                    for stmt in &function.block.stmts {
                        match stmt {
                            syn::Stmt::Expr(expr, _) => pending.push((expr, false)),
                            syn::Stmt::Local(local) => {
                                if let Some(init) = &local.init {
                                    pending.push((&init.expr, false));
                                }
                            }
                            _ => {}
                        }
                    }
                }
                syn::Item::Impl(implementation) => {
                    for member in &implementation.items {
                        if let syn::ImplItem::Fn(function) = member {
                            for stmt in &function.block.stmts {
                                match stmt {
                                    syn::Stmt::Expr(expr, _) => pending.push((expr, false)),
                                    syn::Stmt::Local(local) => {
                                        if let Some(init) = &local.init {
                                            pending.push((&init.expr, false));
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                syn::Item::Mod(module) => {
                    let is_test_module = module
                        .attrs
                        .iter()
                        .any(|attr| ItemMarker(attr).is_cfg_test());
                    if !is_test_module && let Some((_, content)) = &module.content {
                        items.extend(content);
                    }
                }
                syn::Item::Const(constant) => pending.push((constant.expr.as_ref(), false)),
                syn::Item::Static(static_item) => pending.push((&static_item.expr, false)),
                _ => {}
            }
        }
        let mut expanded = Vec::new();
        while let Some((expr, in_branch)) = pending.pop() {
            expanded.push((expr, in_branch));
            recursion(expr, in_branch, &mut pending);
        }
        expansions.push((source, expanded));
    }

    let mut constructed = BTreeSet::new();
    for (_, expanded) in &expansions {
        for &(expr, _) in expanded.iter() {
            match expr {
                syn::Expr::Struct(literal) => {
                    constructed.insert(last_segment(&literal.path));
                }
                syn::Expr::Call(call) => {
                    if let syn::Expr::Path(path) = call.func.as_ref()
                        && let Some(name) = constructor_type(&path.path)
                    {
                        constructed.insert(name);
                    }
                }
                _ => {}
            }
        }
    }

    let mut surfaces = Vec::new();
    for (source, expanded) in &expansions {
        let mut preview_kinds = BTreeSet::new();
        let mut preview_blocks = Vec::new();
        let mut items: Vec<&syn::Item> = source.file.items.iter().collect();
        while let Some(item) = items.pop() {
            match item {
                syn::Item::Fn(function) => {
                    let name = function.sig.ident.to_string();
                    if function.attrs.iter().any(|attr| ItemMarker(attr).is_test()) {
                        if name.ends_with("_ui_png_preview") {
                            preview_kinds.insert(scan::PreviewKind::Png);
                            preview_blocks.push(&function.block);
                        } else if name.ends_with("_ui_mp4_preview") {
                            preview_kinds.insert(scan::PreviewKind::Mp4);
                            preview_blocks.push(&function.block);
                        }
                    }
                }
                syn::Item::Mod(module) => {
                    if let Some((_, content)) = &module.content {
                        items.extend(content);
                    }
                }
                _ => {}
            }
        }

        for item in &source.file.items {
            let syn::Item::Impl(implementation) = item else {
                continue;
            };
            let Some((_, trait_path, _)) = &implementation.trait_ else {
                continue;
            };
            let trait_name = last_segment(trait_path);
            if trait_name != "Render" && trait_name != "RenderOnce" {
                continue;
            }
            let syn::Type::Path(self_path) = implementation.self_ty.as_ref() else {
                continue;
            };
            let type_name = last_segment(&self_path.path);
            let line = implementation.impl_token.span.start().line;
            let owner = source
                .relative_path
                .parent()
                .and_then(Path::file_name)
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default();
            let is_production_reachable = constructed.contains(&type_name);

            let type_snake = type_name.as_str().to_snake_case();
            let delegate_signals: Vec<&(&syn::Expr, bool)> = expansions
                .iter()
                .filter(|(source, _)| {
                    matches!(source.origin, Origin::Methods)
                        && source
                            .relative_path
                            .parent()
                            .and_then(Path::file_name)
                            .is_some_and(|folder| folder.to_str() == Some(type_snake.as_str()))
                })
                .flat_map(|(_, expressions)| expressions.iter())
                .collect();

            let mut animation_signals = BTreeSet::new();
            let mut style_signals = BTreeSet::new();
            for &(expr, in_branch) in expanded.iter().chain(delegate_signals.iter().copied()) {
                if let syn::Expr::MethodCall(call) = expr {
                    let method = call.method.to_string();
                    if method == "with_animation" || method == "request_animation_frame" {
                        animation_signals.insert(method.clone());
                    }
                    if method == "spawn"
                        && matches!(
                            call.receiver.as_ref(),
                            syn::Expr::Path(path) if path.path.is_ident("cx")
                        )
                        && call
                            .args
                            .iter()
                            .any(|arg| format!("{arg:?}").contains("Timer"))
                    {
                        animation_signals.insert("cx.spawn + timer".to_string());
                    }
                    if in_branch && is_style_method(&method) {
                        style_signals.insert(method);
                    }
                }
                if in_branch
                    && let syn::Expr::Call(call) = expr
                    && let syn::Expr::Path(path) = call.func.as_ref()
                    && COLOUR_CONSTRUCTORS.contains(&last_segment(&path.path).as_str())
                {
                    style_signals.insert("colour".to_string());
                }
                if let syn::Expr::Path(path) = expr {
                    let name = last_segment(&path.path);
                    if name == "Animation" {
                        animation_signals.insert(name);
                    }
                    if is_timer_after(&path.path) {
                        animation_signals.insert("Timer::after".to_string());
                    }
                }
            }

            let mut states = BTreeSet::new();
            for block in &preview_blocks {
                let mut pending: Vec<(&syn::Expr, bool)> = Vec::new();
                for stmt in &block.stmts {
                    match stmt {
                        syn::Stmt::Expr(expr, _) => pending.push((expr, false)),
                        syn::Stmt::Local(local) => {
                            if let Some(init) = &local.init {
                                pending.push((&init.expr, false));
                            }
                        }
                        _ => {}
                    }
                }
                while let Some((expr, _)) = pending.pop() {
                    if let syn::Expr::Struct(literal) = expr
                        && last_segment(&literal.path) == type_name
                    {
                        states.insert(format!("{literal:?}"));
                    }
                    recursion(expr, false, &mut pending);
                }
            }

            surfaces.push(scan::RenderSurface {
                relative_path: source.relative_path.to_path_buf(),
                line,
                type_name,
                owner,
                preview_kinds: preview_kinds.iter().copied().collect(),
                animation_signals: animation_signals.into_iter().collect(),
                style_signals: style_signals.into_iter().collect(),
                state_count: states.len(),
                is_production_reachable,
            });
        }
    }

    surfaces
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use lele_lint::Project;

    use super::render_surfaces;
    use crate::scan;

    #[test]
    fn test_usage() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/board_view.rs"),
            syn::parse_str(
                "pub struct BoardView { active: bool }
                 impl Render for BoardView {
                     fn render(&mut self) {
                         if self.active {
                              let _ = self.bg(1).rounded(px(1)).opacity(0.5);
                          }
                     }
                 }
                 #[cfg(test)] mod tests {
                     #[test] fn board_view_ui_png_preview() {
                         let _ = BoardView { active: true };
                         let _ = BoardView { active: false };
                     }
                 }",
            )
            .unwrap(),
        );
        project.parsed_files.insert(
            PathBuf::from("main.rs"),
            syn::parse_str("fn main() { cx.new(|_| BoardView { active: true }); }").unwrap(),
        );
        let surfaces = render_surfaces(&scan::GpuiScan(&project));
        assert_eq!(surfaces.len(), 1);
        let surface = &surfaces[0];
        assert_eq!(surface.type_name, "BoardView");
        assert_eq!(surface.owner, "views");
        assert!(surface.is_production_reachable);
        assert_eq!(surface.preview_kinds, vec![scan::PreviewKind::Png]);
        assert_eq!(
            surface.style_signals,
            vec![
                "bg".to_string(),
                "opacity".to_string(),
                "rounded".to_string()
            ]
        );
        assert_eq!(surface.state_count, 2);
        assert_eq!(surface.animation_signals, Vec::<String>::new());
    }

    #[test]
    fn test_animation_and_mp4_preview() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/animated_banner.rs"),
            syn::parse_str(
                "pub struct AnimatedBanner;
                 impl RenderOnce for AnimatedBanner {
                     fn render_once(self) { let _ = self.with_animation(1); }
                 }
                 #[cfg(test)] mod tests {
                     #[test] fn animated_banner_ui_mp4_preview() {}
                 }",
            )
            .unwrap(),
        );
        let surfaces = render_surfaces(&scan::GpuiScan(&project));
        assert_eq!(surfaces.len(), 1);
        assert!(!surfaces[0].is_production_reachable);
        assert_eq!(surfaces[0].preview_kinds, vec![scan::PreviewKind::Mp4]);
        assert!(
            surfaces[0]
                .animation_signals
                .contains(&"with_animation".to_string())
        );
    }

    #[test]
    fn test_inline_test_constructor_is_not_production() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/local_only.rs"),
            syn::parse_str(
                "struct LocalOnly { active: bool }
                 impl Render for LocalOnly {}
                 #[cfg(test)] mod tests {
                     #[test] fn local_only_ui_png_preview() {
                         let _ = LocalOnly { active: true };
                     }
                 }",
            )
            .unwrap(),
        );
        let surfaces = render_surfaces(&scan::GpuiScan(&project));
        assert_eq!(surfaces.len(), 1);
        assert!(!surfaces[0].is_production_reachable);
    }

    #[test]
    fn test_cfg_test_module_file_is_excluded() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/helpers.rs"),
            syn::parse_str("struct Helper; impl Render for Helper {}").unwrap(),
        );
        project.parsed_files.insert(
            PathBuf::from("views/mod.rs"),
            syn::parse_str("#[cfg(test)] mod helpers;").unwrap(),
        );
        let surfaces = render_surfaces(&scan::GpuiScan(&project));
        assert!(surfaces.is_empty());
    }

    #[test]
    fn test_delegate_body_animation_and_style_signals() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/animated_banner.rs"),
            syn::parse_str(
                "pub struct AnimatedBanner { active: bool }
                 #[atomic_delegates]
                 impl RenderOnce for AnimatedBanner { fn render(self) {} }
                 pub fn build_banner() -> AnimatedBanner { AnimatedBanner { active: true } }
                 #[cfg(test)] mod tests {
                     #[test] fn animated_banner_ui_png_preview() {}
                 }",
            )
            .unwrap(),
        );
        project.methods_parsed_files.insert(
            PathBuf::from("animated_banner/render_once_render.rs"),
            syn::parse_str(
                "pub fn render_once_render(view: AnimatedBanner) {
                     if view.active { let _ = view.bg(1); }
                     let _ = view.with_animation(1);
                 }",
            )
            .unwrap(),
        );
        let surfaces = render_surfaces(&scan::GpuiScan(&project));
        assert_eq!(surfaces.len(), 1);
        let surface = &surfaces[0];
        assert_eq!(
            surface.relative_path,
            PathBuf::from("views/animated_banner.rs")
        );
        assert_eq!(surface.line, 3);
        assert!(surface.is_production_reachable);
        assert_eq!(surface.preview_kinds, vec![scan::PreviewKind::Png]);
        assert_eq!(
            surface.animation_signals,
            vec!["with_animation".to_string()]
        );
        assert_eq!(surface.style_signals, vec!["bg".to_string()]);
    }

    #[test]
    fn test_card_view_delegate_branch_colour_and_opacity() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/card_view.rs"),
            syn::parse_str(
                "pub struct CardView { tapped: bool, is_land: bool }
                 #[atomic_delegates]
                 impl RenderOnce for CardView { fn render_once(self) {} }
                 pub fn build_card_view() -> CardView { CardView { tapped: false, is_land: true } }
                 #[cfg(test)] mod tests {
                     #[test] fn card_view_ui_png_preview() {
                         let _ = CardView { tapped: false, is_land: true };
                     }
                 }",
            )
            .unwrap(),
        );
        project.methods_parsed_files.insert(
            PathBuf::from("card_view/render_once_render.rs"),
            syn::parse_str(
                "pub fn render_once_render(view: CardView, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
                     let tint = if view.is_land {
                         rgb(LAND_TINT)
                     } else {
                         rgb(CREATURE_TINT)
                     };
                     let mut tile = div()
                         .w(px(100.0))
                         .h(px(140.0))
                         .flex()
                         .flex_col()
                         .justify_between()
                         .rounded(px(8.0))
                         .border_1()
                         .border_color(rgb(CARD_BORDER))
                         .bg(tint)
                         .p(px(6.0))
                         .child(div().text_xs().child(view.tapped.to_string()));
                     if view.tapped {
                         tile = tile.opacity(0.5).child(div().text_xs().child(\"tapped\"));
                     }
                     if let Some(on_click) = view.on_click {
                         tile.on_click(on_click)
                     } else {
                         tile
                     }
                 }",
            )
            .unwrap(),
        );
        let surfaces = render_surfaces(&scan::GpuiScan(&project));
        assert_eq!(surfaces.len(), 1);
        let surface = &surfaces[0];
        assert_eq!(surface.type_name, "CardView");
        assert_eq!(surface.relative_path, PathBuf::from("views/card_view.rs"));
        assert_eq!(
            surface.style_signals,
            vec![
                "colour".to_string(),
                "opacity".to_string(),
                "text_xs".to_string()
            ]
        );
        assert!(!surface.style_signals.contains(&"child".to_string()));
        assert!(!surface.style_signals.contains(&"on_click".to_string()));
        assert!(!surface.style_signals.contains(&"id".to_string()));
    }

    #[test]
    fn test_count_stack_delegate_without_branch_has_no_style_signals() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/count_stack.rs"),
            syn::parse_str(
                "pub struct CountStack { count: u32 }
                 #[atomic_delegates]
                 impl RenderOnce for CountStack { fn render_once(self) {} }
                 pub fn build_stack() -> CountStack { CountStack { count: 0 } }
                 #[cfg(test)] mod tests {
                     #[test] fn count_stack_ui_png_preview() {}
                 }",
            )
            .unwrap(),
        );
        project.methods_parsed_files.insert(
            PathBuf::from("count_stack/render_once_render.rs"),
            syn::parse_str(
                "pub fn render_once_render(view: CountStack, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
                     div()
                         .w(px(80.0))
                         .h(px(80.0))
                         .flex()
                         .flex_col()
                         .justify_between()
                         .rounded(px(4.0))
                         .border_1()
                         .border_color(rgb(CARD_BORDER))
                         .bg(rgb(STACK_BACKGROUND))
                         .p(px(4.0))
                         .child(div().text_xs().child(view.count.to_string()))
                         .child(div().text_sm().justify_end().child(view.count.to_string()))
                 }",
            )
            .unwrap(),
        );
        let surfaces = render_surfaces(&scan::GpuiScan(&project));
        assert_eq!(surfaces.len(), 1);
        assert_eq!(surfaces[0].style_signals, Vec::<String>::new());
    }
}
