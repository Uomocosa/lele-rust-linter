use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;

use syn::visit::Visit;

use crate::Entry;
use crate::MemberUseCache;
use crate::TypeUseVisitor;

pub fn used_names_in(cache: &MemberUseCache, member_dir: &Path) -> BTreeSet<String> {
    let cached = cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(names) = cached.get(member_dir) {
        return names.clone();
    }
    drop(cached);
    let entries = Entry::walk(member_dir, member_dir).unwrap_or_default();
    let (parsed, _) = Entry::parse_all(&entries);
    let mut names = BTreeSet::new();
    for (rel_path, file) in &parsed {
        let mut used = BTreeMap::new();
        let mut non_type = BTreeMap::new();
        let mut visitor = TypeUseVisitor {
            users_of: &mut used,
            non_type_users_of: &mut non_type,
            enclosing: None,
            context: rel_path.display().to_string(),
            is_inside_use_item: false,
            count_use_items: true,
        };
        visitor.visit_file(file);
        names.extend(non_type.into_keys());
    }
    cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(member_dir.to_path_buf(), names.clone());
    names
}

#[cfg(test)]
mod tests {
    use super::used_names_in;
    use crate::MemberUseCache;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("consumer.rs"),
            "pub struct Consumer { part: Part }",
        )
        .unwrap();
        let cache = MemberUseCache::default();
        assert!(used_names_in(&cache, dir.path()).contains("Part"));
        assert!(used_names_in(&cache, dir.path()).contains("Part"));
    }

    #[test]
    fn foreign_use_item_names_are_counted() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("reexport.rs"),
            "pub use crate::terms::Orphan;",
        )
        .unwrap();
        let cache = MemberUseCache::default();
        assert!(used_names_in(&cache, dir.path()).contains("Orphan"));
    }
}
