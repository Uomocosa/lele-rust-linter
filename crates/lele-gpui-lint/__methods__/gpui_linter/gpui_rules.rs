use lele_lint::traits::Rule;

use crate::rules;

pub fn gpui_rules() -> Vec<Box<dyn Rule>> {
    let mut rules: Vec<Box<dyn Rule>> = Vec::new();
    rules::gpui_render_png::GpuiRenderPng::register(&mut rules);
    rules
}

#[cfg(test)]
mod tests {
    use super::gpui_rules;

    #[test]
    fn test_usage() {
        let rules = gpui_rules();
        assert_eq!(rules.len(), 1);
        assert!(rules.iter().any(|rule| rule.name() == "gpui_render_png"));
    }
}
