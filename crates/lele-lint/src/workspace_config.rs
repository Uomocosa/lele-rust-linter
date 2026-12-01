use std::path::Path;
use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::Error;
use crate::WorkspaceSection;

#[derive(Debug, Default, Deref)]
pub struct WorkspaceConfig(pub WorkspaceSection);

#[atomic_delegates]
impl WorkspaceConfig {
    pub fn try_from_path(path: impl AsRef<Path>) -> Result<Self, Error> {}
}

#[atomic_delegates]
impl WorkspaceConfig {
    pub fn find_start(start: &Path) -> Result<(Self, PathBuf), Error> {}
    pub fn member_dirs(&self, root: &Path) -> Result<Vec<PathBuf>, Error> {}
}

// no test_usage necessary
