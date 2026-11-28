use crate::ModDecl;
use crate::ModuleInfo;
use crate::Reexport;

pub fn parse_mod_rs(content: &str) -> (Vec<ModDecl>, Vec<Reexport>) {
    let file = match syn::parse_file(content) {
        Ok(f) => f,
        Err(_) => return (Vec::new(), Vec::new()),
    };

    let mut decls = Vec::new();
    let mut reexports = Vec::new();

    for item in file.items {
        match item {
            syn::Item::Mod(m) => {
                decls.push(ModDecl {
                    name: m.ident.to_string(),
                    is_public: matches!(m.vis, syn::Visibility::Public(_)),
                    cfg: ModuleInfo::cfg_attribute(&m.attrs),
                });
            }
            syn::Item::Use(u) => {
                if matches!(u.vis, syn::Visibility::Public(_)) {
                    reexports.extend(ModuleInfo::extract_reexport(&u.tree));
                }
            }
            _ => {}
        }
    }

    (decls, reexports)
}

#[cfg(test)]
mod tests {
    use super::parse_mod_rs;

    #[test]
    fn test_usage() {
        let (decls, reexports) = parse_mod_rs("mod player;\npub use player::Player;\n");
        assert_eq!(decls.len(), 1);
        assert_eq!(reexports.len(), 1);
        assert_eq!(reexports[0].segments, vec!["player", "Player"]);
    }

    #[test]
    fn test_usage_grouped_reexport_expands_leaves() {
        let (_, reexports) = parse_mod_rs("pub use crate::stock::{Item, Other};\n");
        assert_eq!(reexports.len(), 2);
        assert_eq!(reexports[0].segments, vec!["crate", "stock", "Item"]);
        assert_eq!(reexports[1].segments, vec!["crate", "stock", "Other"]);
    }
}
