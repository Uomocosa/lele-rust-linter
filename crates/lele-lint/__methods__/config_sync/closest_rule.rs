use crate::traits::Rule;

pub fn closest_rule(name: &str, namespace: &str, rules: &[Box<dyn Rule>]) -> Option<String> {
    let mut best: Option<(&str, usize)> = None;
    for rule in rules {
        if rule.namespace() != namespace {
            continue;
        }
        let candidate = rule.name();
        let mut previous: Vec<usize> = (0..=candidate.len()).collect();
        for (row_index, left) in name.bytes().enumerate() {
            let mut current = Vec::with_capacity(previous.len());
            current.push(row_index.saturating_add(1));
            for (right, (diagonal, above)) in candidate.bytes().zip(
                previous
                    .iter()
                    .copied()
                    .zip(previous.iter().copied().skip(1)),
            ) {
                let insertion = current
                    .last()
                    .copied()
                    .unwrap_or(usize::MAX)
                    .saturating_add(1);
                let deletion = above.saturating_add(1);
                let substitution = diagonal.saturating_add(usize::from(left != right));
                current.push(insertion.min(deletion).min(substitution));
            }
            previous = current;
        }
        let distance = previous.last().copied().unwrap_or(usize::MAX);
        if best.is_none_or(|(_, smallest)| distance < smallest) {
            best = Some((candidate, distance));
        }
    }
    best.map(|(candidate, _)| candidate.to_owned())
}

#[cfg(test)]
mod tests {
    use super::closest_rule;
    use crate::Linter;

    #[test]
    fn test_usage() {
        let linter = Linter::default();
        assert_eq!(
            closest_rule("doc", "lint", &linter.rules).as_deref(),
            Some("docs")
        );
        assert_eq!(
            closest_rule("no_coment", "lint", &linter.rules).as_deref(),
            Some("no_comments")
        );
        assert_eq!(closest_rule("doc", "bevy", &linter.rules), None);
    }
}
