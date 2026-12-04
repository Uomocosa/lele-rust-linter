use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::path::Path;
use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;

use crate::common;
use crate::AllowWhitelistEntry;
use crate::BoundaryEntry;
use crate::CollectionWrapperEntry;
use crate::Config;
use crate::DirFacts;
use crate::DunderPath;
use crate::Entry;
use crate::EntryPoint;
use crate::Error;
use crate::FlatDirEntry;
use crate::GlobImportEntry;
use crate::InlineTraitMethodsEntry;
use crate::ModuleInfoMap;
use crate::NoDelegatesEntry;
use crate::Origin;
use crate::ParseFailure;
use crate::ParsedSource;
use crate::PreludeEntry;
use crate::RustfmtKey;
use crate::ScannedDir;
use crate::TestUsageMode;

#[derive(Default)]
pub struct Project {
    pub root: PathBuf,
    pub config_dir: PathBuf,
    pub src_dir: PathBuf,
    pub extra_src_dirs: Vec<PathBuf>,
    pub layout_roots: Vec<PathBuf>,
    pub entries: Vec<Entry>,
    pub module_info: ModuleInfoMap,
    pub parsed_files: HashMap<PathBuf, syn::File>,
    pub dunder_paths: Vec<DunderPath>,
    pub clippy_allow_whitelist: Vec<AllowWhitelistEntry>,
    pub entry_points: Vec<EntryPoint>,
    pub collection_wrappers: Vec<CollectionWrapperEntry>,
    pub no_delegates: Vec<NoDelegatesEntry>,
    pub inline_trait_methods: Vec<InlineTraitMethodsEntry>,
    pub e2e_test_dirs: Vec<PathBuf>,
    pub methods_dir: Option<PathBuf>,
    pub methods_entries: Vec<Entry>,
    pub methods_parsed_files: HashMap<PathBuf, syn::File>,
    pub example_entries: Vec<Entry>,
    pub example_parsed_files: HashMap<PathBuf, syn::File>,
    pub boundaries: Vec<BoundaryEntry>,
    pub flat_dirs: Vec<FlatDirEntry>,
    pub glob_imports: Vec<GlobImportEntry>,
    pub preludes: Vec<PreludeEntry>,
    pub test_usage_mode: Option<TestUsageMode>,
    pub test_usage_folders: Vec<PathBuf>,
    pub no_tests_folders: Vec<PathBuf>,
    pub docs_folders: Vec<PathBuf>,
    pub companion_colocation_folders: Vec<PathBuf>,
    pub parse_failures: Vec<ParseFailure>,
    pub rustfmt_one_liners: BTreeMap<RustfmtKey, bool>,
}

#[atomic_delegates]
impl Project {
    pub fn try_from_start_dir_and_scan_folders(
        start_dir: Option<&Path>,
        scan_folders: Option<&[PathBuf]>,
    ) -> Result<Self, Error> {
    }
    pub(crate) fn try_from_folders(base_path: &Path, folders: &[PathBuf]) -> Result<Self, Error> {}
}

#[atomic_delegates]
impl Project {
    pub fn apply_layout(&mut self, config: &Config) -> Result<(), Error> {}
    pub fn apply_rule_knobs(project: &mut Project, config: &Config) -> Result<(), Error> {}
    pub fn load_config(&self) -> Result<Config, Error> {}
    pub fn find_cargo_root(start: &Path) -> Result<PathBuf, Error> {}
    pub fn sources(&self) -> impl Iterator<Item = ParsedSource<'_>> {}
    pub fn collect_declared(&self) -> BTreeMap<String, common::DeclaredType> {}
    pub fn sync_methods(&self) -> Result<(), Error> {}
    pub fn is_in_dunder_dir(&self, rel_path: &Path) -> bool {}
    pub fn is_dunder_file_path(&self, rel_path: &Path) -> bool {}
    pub fn is_dunder_path(&self, rel_path: &Path) -> bool {}
    pub fn is_exempt_source_path(&self, rel_path: &Path) -> bool {}
    pub fn absolute_src_path(&self, rel_path: &Path) -> PathBuf {}
    pub fn root_name_for_rel(&self, rel_path: &Path) -> String {}
    pub fn collect_shell_roots(&self) -> BTreeMap<(String, String), BTreeSet<String>> {}
    pub fn collect_type_roots(&self) -> BTreeMap<String, BTreeMap<String, PathBuf>> {}
    pub fn split_methods_rel(&self, rel: &Path) -> (Option<String>, PathBuf) {}
    pub fn methods_root_name(&self) -> String {}
    pub fn layout_root_names(&self) -> Vec<String> {}
    pub fn methods_in_root(&self, type_snake: &str, root: &str) -> BTreeSet<String> {}
    pub fn dunder_dir(&self) -> Option<String> {}
    pub fn content_sources(&self) -> impl Iterator<Item = ParsedSource<'_>> {}
    pub fn dir_facts(&self, origin: Origin, rel_path: &Path) -> DirFacts {}
    pub fn fill_rustfmt_answers(&mut self) -> Result<(), Error> {}
    pub fn rustfmt_one_liner(&self, rel_path: &Path, stmt: &syn::Stmt) -> bool {}
}

#[rustfmt::skip]
impl Project {
    pub fn get_parsed(&self, rel_path: &Path) -> Option<&syn::File> {
        self.parsed_files.get(rel_path)
    }
    pub fn is_multi_root(&self) -> bool { self.layout_roots.len() > 1 }
}

#[rustfmt::skip]
impl Project {
    pub fn config_path(&self, file: &Path) -> PathBuf { self.config_base().join(file) }
    pub fn is_in_crate(&self, path: &Path) -> bool {
        Self::canonical_or_self(path).starts_with(Self::canonical_or_self(&self.root))
    }
    pub fn same_file(left: &Path, right: &Path) -> bool {
        Self::canonical_or_self(left) == Self::canonical_or_self(right)
    }
}

impl Project {
    pub fn config_base(&self) -> PathBuf {
        if self.config_dir.as_os_str().is_empty() {
            self.root.clone()
        } else {
            self.config_dir.clone()
        }
    }
    pub fn absolute_path(&self, origin: Origin, rel_path: &Path) -> PathBuf {
        match origin {
            Origin::Src => self.absolute_src_path(rel_path),
            Origin::Methods => self
                .methods_dir
                .clone()
                .unwrap_or_else(|| self.root.join("mtds"))
                .join(rel_path),
            Origin::Examples => self.root.join("examples").join(rel_path),
        }
    }
}

impl Project {
    pub fn methods_mount_name(&self) -> String {
        let name = self.methods_root_name();
        if name == "mtds" {
            return String::from("methods");
        }
        name.strip_prefix("__")
            .and_then(|inner| inner.strip_suffix("__"))
            .unwrap_or(&name)
            .to_string()
    }
    pub(crate) fn module_cfgs(module_info: &ModuleInfoMap) -> common::ModuleCfgMap {
        let mut map = common::ModuleCfgMap::new();
        for info in module_info.values() {
            let base = common::SourcePath(&info.rel_path).module_path();
            for decl in &info.declarations {
                let Some(cfg) = &decl.cfg else {
                    continue;
                };
                let mut child = base.clone();
                child.push(decl.name.clone());
                map.insert(child, cfg.clone());
            }
        }
        map
    }
    pub(crate) fn write_if_changed(path: &Path, content: &str) -> Result<(), Error> {
        if std::fs::read_to_string(path).ok().as_deref() == Some(content) {
            return Ok(());
        }
        std::fs::write(path, content)?;
        Ok(())
    }
}

#[rustfmt::skip]
impl Project {
    pub(crate) fn canonical_or_self(path: &Path) -> PathBuf { std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()) }
}

#[atomic_delegates]
impl Project {
    pub(crate) fn file_cfgs(map: &common::ModuleCfgMap, rel_path: &Path) -> Vec<String> {}
    pub(crate) fn is_in_rule_folders(&self, folders: &[PathBuf], rel_path: &Path) -> bool {}
    pub(crate) fn lexical_absolute(path: &Path) -> PathBuf {}
    pub(crate) fn scan_examples(root: &Path) -> Result<ScannedDir, Error> {}
    pub(crate) fn src_index_for_rel(&self, rel_path: &Path) -> usize {}
    pub(crate) fn collect_rustfmt_candidates(&self) -> Result<Vec<(RustfmtKey, String)>, Error> {}
    pub(crate) fn run_rustfmt(&self, source: &str) -> Result<String, Error> {}
    pub(crate) fn crate_edition(&self) -> String {}
    pub(crate) fn rustfmt_max_width(&self) -> usize {}
    pub(crate) fn statement_text(source: &str, stmt: &syn::Stmt) -> String {}
    pub(crate) fn rustfmt_source(candidates: &[(RustfmtKey, String)]) -> String {}
    pub(crate) fn rustfmt_answers(
        output: &str,
        keys: &[RustfmtKey],
        max_width: usize,
    ) -> Result<BTreeMap<RustfmtKey, bool>, Error> {
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::Origin;
    use crate::Project;

    #[test]
    fn test_usage() {
        let mut project = Project::default();
        project
            .parsed_files
            .insert(PathBuf::from("a.rs"), syn::parse_str("").unwrap());
        project
            .methods_parsed_files
            .insert(PathBuf::from("b.rs"), syn::parse_str("").unwrap());
        project
            .example_parsed_files
            .insert(PathBuf::from("c.rs"), syn::parse_str("").unwrap());
        let origins: Vec<Origin> = project
            .content_sources()
            .map(|source| source.origin)
            .collect();
        assert_eq!(origins.len(), 2);
        assert!(!origins.contains(&Origin::Examples));
    }

    #[test]
    fn test_usage_multi_root_helpers() {
        let dir = tempfile::tempdir().unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            src_dir: dir.path().join("src"),
            extra_src_dirs: vec![dir.path().join("ui")],
            layout_roots: vec![PathBuf::from("src"), PathBuf::from("ui")],
            ..Project::default()
        };
        assert!(project.is_multi_root());
        assert_eq!(
            project.layout_root_names(),
            vec!["src".to_string(), "ui".to_string()]
        );
        assert_eq!(project.methods_root_name(), "mtds");
        assert_eq!(Project::default().methods_root_name(), "mtds");
        let named = Project {
            methods_dir: Some(dir.path().join("custom_methods")),
            ..Project::default()
        };
        assert_eq!(named.methods_root_name(), "custom_methods");
        assert_eq!(project.methods_mount_name(), "methods");
        assert_eq!(Project::default().methods_mount_name(), "methods");
        assert_eq!(named.methods_mount_name(), "custom_methods");
        assert!(!Project::default().is_multi_root());
    }
}
