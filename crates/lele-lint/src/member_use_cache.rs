use std::collections::BTreeSet;
use std::collections::HashMap;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::OnceLock;

use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::CompanionGraph;

#[derive(Deref, Default)]
pub struct MemberUseCache(pub Mutex<HashMap<PathBuf, BTreeSet<String>>>);

impl MemberUseCache {
    #[rustfmt::skip]
    pub(crate) fn process_wide() -> &'static Self {
        static CACHE: OnceLock<MemberUseCache> = OnceLock::new();
        CACHE.get_or_init(MemberUseCache::default)
    }
}

#[atomic_delegates]
impl MemberUseCache {
    pub(crate) fn add_foreign_users(&self, graph: &mut CompanionGraph, project_root: &Path) {}
    pub(crate) fn used_names_in(&self, member_dir: &Path) -> BTreeSet<String> {}
}

#[cfg(test)]
mod tests {
    use crate::MemberUseCache;

    #[test]
    fn test_usage() {
        let first = MemberUseCache::process_wide();
        assert!(std::ptr::eq(first, MemberUseCache::process_wide()));
    }
}
