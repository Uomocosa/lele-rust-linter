use std::path::Path;
use std::path::PathBuf;

use proc_macro::TokenStream;
use quote::quote;
use syn::Ident;
use syn::ItemImpl;
use syn::LitStr;
use syn::spanned::Spanned;

#[proc_macro]
pub fn rule_examples(input: TokenStream) -> TokenStream {
    <ExampleFolderScan as TryFrom<proc_macro2::TokenStream>>::try_from(input.into())
        .and_then(ExampleFolderScan::listing)
        .unwrap_or_else(|error| error.to_compile_error())
        .into()
}

#[proc_macro_attribute]
pub fn lele_rule(args: TokenStream, item: TokenStream) -> TokenStream {
    syn::parse2::<RuleAttribute>(args.into())
        .and_then(|rule| rule.expand(item.into()))
        .unwrap_or_else(|error| error.to_compile_error())
        .into()
}

pub(crate) struct ExampleFolderScan {
    scan_root: PathBuf,
    folder: LitStr,
    files: Vec<PathBuf>,
}

impl TryFrom<proc_macro2::TokenStream> for ExampleFolderScan {
    type Error = syn::Error;

    fn try_from(input_tokens: proc_macro2::TokenStream) -> Result<Self, Self::Error> {
        let folder = syn::parse2::<LitStr>(input_tokens)?;
        Ok(Self {
            scan_root: Self::scan_root(&folder),
            folder,
            files: Vec::new(),
        })
    }
}

impl ExampleFolderScan {
    pub(crate) fn scan_root(folder: &LitStr) -> PathBuf {
        let manifest = std::env::var_os("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .unwrap_or_default();
        manifest.join("rule_examples").join(folder.value())
    }

    pub(crate) fn listing(mut self) -> syn::Result<proc_macro2::TokenStream> {
        self.collect_files()?;
        self.empty_folder_violation()?;
        Ok(self.listing_tokens())
    }

    pub(crate) fn collect_files(&mut self) -> syn::Result<()> {
        fn recursion(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
            for entry in std::fs::read_dir(dir)? {
                let path = entry?.path();
                if path.is_dir() {
                    recursion(&path, files)?;
                } else {
                    files.push(path);
                }
            }
            Ok(())
        }
        recursion(&self.scan_root, &mut self.files).map_err(|error| {
            syn::Error::new(
                self.folder.span(),
                format!("cannot read `{}`: {error}", self.scan_root.display()),
            )
        })
    }

    pub(crate) fn empty_folder_violation(&self) -> syn::Result<()> {
        if !self.files.is_empty() {
            return Ok(());
        }
        Err(syn::Error::new(
            self.folder.span(),
            format!("`{}` holds no example files", self.scan_root.display()),
        ))
    }

    pub(crate) fn listing_tokens(&self) -> proc_macro2::TokenStream {
        let entries = self.sorted_entries();
        let items = entries.iter().map(|(relative, absolute)| {
            quote! { ExampleFile { path: #relative, source: include_str!(#absolute) } }
        });
        quote! { &[#(#items),*] }
    }

    pub(crate) fn sorted_entries(&self) -> Vec<(String, String)> {
        let mut pairs = self.entry_pairs();
        pairs.sort_by_key(|(relative, _)| (relative.matches('/').count(), relative.clone()));
        pairs
    }

    pub(crate) fn entry_pairs(&self) -> Vec<(String, String)> {
        self.files
            .iter()
            .filter_map(|file| {
                let relative = file
                    .strip_prefix(&self.scan_root)
                    .ok()?
                    .to_str()?
                    .replace('\\', "/");
                Some((relative, file.to_str()?.to_owned()))
            })
            .collect()
    }
}

pub(crate) struct RuleAttribute {
    code: LitStr,
    name: LitStr,
    category: Ident,
    summary: LitStr,
    why: LitStr,
    fix: LitStr,
    namespace: Option<LitStr>,
    examples: Option<LitStr>,
}

impl syn::parse::Parse for RuleAttribute {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let span = input.span();
        let mut code = None;
        let mut name = None;
        let mut category = None;
        let mut summary = None;
        let mut why = None;
        let mut fix = None;
        let mut namespace = None;
        let mut examples = None;
        while !input.is_empty() {
            let key: Ident = input.parse()?;
            input.parse::<syn::Token![=]>()?;
            match key.to_string().as_str() {
                "code" => Self::assign(&mut code, input.parse()?, &key)?,
                "name" => Self::assign(&mut name, input.parse()?, &key)?,
                "category" => Self::assign(&mut category, input.parse()?, &key)?,
                "summary" => Self::assign(&mut summary, input.parse()?, &key)?,
                "why" => Self::assign(&mut why, input.parse()?, &key)?,
                "fix" => Self::assign(&mut fix, input.parse()?, &key)?,
                "namespace" => Self::assign(&mut namespace, input.parse()?, &key)?,
                "examples" => Self::assign(&mut examples, input.parse()?, &key)?,
                other => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown `lele_rule` argument `{other}`; expected code, name, category, summary, why, fix, namespace, examples"
                        ),
                    ));
                }
            }
            if !input.is_empty() {
                input.parse::<syn::Token![,]>()?;
            }
        }
        Ok(Self {
            code: Self::required(code, "code", span)?,
            name: Self::required(name, "name", span)?,
            category: Self::required(category, "category", span)?,
            summary: Self::required(summary, "summary", span)?,
            why: Self::required(why, "why", span)?,
            fix: Self::required(fix, "fix", span)?,
            namespace,
            examples,
        })
    }
}

impl RuleAttribute {
    pub(crate) fn assign<T>(slot: &mut Option<T>, value: T, key: &Ident) -> syn::Result<()> {
        if slot.is_some() {
            Err(syn::Error::new(
                key.span(),
                format!("duplicate `lele_rule` argument `{key}`"),
            ))
        } else {
            *slot = Some(value);
            Ok(())
        }
    }

    pub(crate) fn required<T>(
        value: Option<T>,
        argument: &str,
        span: proc_macro2::Span,
    ) -> syn::Result<T> {
        value.ok_or_else(|| {
            syn::Error::new(
                span,
                format!("`lele_rule` is missing required argument `{argument}`"),
            )
        })
    }

    pub(crate) fn expand(
        &self,
        item: proc_macro2::TokenStream,
    ) -> syn::Result<proc_macro2::TokenStream> {
        match syn::parse2::<syn::Item>(item)? {
            syn::Item::Impl(imp) if imp.trait_.is_some() => self.expansion_of(&imp),
            other => Err(syn::Error::new(
                other.span(),
                "`lele_rule` must be applied to an `impl <Trait> for <Type>` block",
            )),
        }
    }

    pub(crate) fn expansion_of(&self, imp: &ItemImpl) -> syn::Result<proc_macro2::TokenStream> {
        let bad = self.listing("bad")?;
        let good = self.listing("good")?;
        Ok(self.expanded_with(imp, &bad, &good))
    }

    pub(crate) fn listing(&self, kind: &str) -> syn::Result<proc_macro2::TokenStream> {
        let folder = LitStr::new(
            &format!("{}/{kind}", self.examples_folder().value()),
            self.name.span(),
        );
        <ExampleFolderScan as TryFrom<proc_macro2::TokenStream>>::try_from(quote!(#folder))?
            .listing()
    }

    pub(crate) fn examples_folder(&self) -> &LitStr {
        self.examples.as_ref().unwrap_or(&self.name)
    }

    pub(crate) fn expanded_with(
        &self,
        imp: &ItemImpl,
        bad: &proc_macro2::TokenStream,
        good: &proc_macro2::TokenStream,
    ) -> proc_macro2::TokenStream {
        let trait_impl = self.trait_impl_with_accessors(imp);
        let inherent_impl = self.inherent_impl(imp, bad, good);
        quote!(#trait_impl #inherent_impl)
    }

    pub(crate) fn trait_impl_with_accessors(&self, imp: &ItemImpl) -> proc_macro2::TokenStream {
        let mut imp = imp.clone();
        imp.items = self.accessor_items().into_iter().chain(imp.items).collect();
        quote!(#imp)
    }

    pub(crate) fn accessor_items(&self) -> Vec<syn::ImplItem> {
        let mut items = vec![
            syn::parse_quote!(
                fn name(&self) -> &'static str {
                    Self::NAME
                }
            ),
            syn::parse_quote!(
                fn code(&self) -> &'static str {
                    Self::CODE
                }
            ),
            syn::parse_quote!(
                fn doc(&self) -> RuleDoc {
                    Self::DOC
                }
            ),
        ];
        items.extend(self.namespace_item());
        items
    }

    pub(crate) fn namespace_item(&self) -> Option<syn::ImplItem> {
        let namespace = self.namespace.as_ref()?;
        Some(syn::parse_quote!(
            fn namespace(&self) -> &'static str { #namespace }
        ))
    }

    pub(crate) fn inherent_impl(
        &self,
        imp: &ItemImpl,
        bad: &proc_macro2::TokenStream,
        good: &proc_macro2::TokenStream,
    ) -> proc_macro2::TokenStream {
        let self_ty = &imp.self_ty;
        let name = &self.name;
        let code = &self.code;
        let category = &self.category;
        let summary = &self.summary;
        let why = &self.why;
        let fix = &self.fix;
        quote! {
            impl #self_ty {
                pub const NAME: &'static str = #name;
                pub const CODE: &'static str = #code;
                pub const DOC: RuleDoc = RuleDoc {
                    category: Category::#category,
                    summary: #summary,
                    why: #why,
                    fix: #fix,
                    bad: #bad,
                    good: #good,
                };
                pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
                    rules.push(Box::new(#self_ty));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ExampleFolderScan;
    use super::RuleAttribute;
    use quote::quote;

    #[test]
    fn test_usage() {
        let tokens = <ExampleFolderScan as TryFrom<proc_macro2::TokenStream>>::try_from(quote!(
            "order_check"
        ))
        .expect("folder literal parses")
        .listing()
        .expect("fixture folder is scanned");
        let expanded = tokens.to_string();
        let first = expanded.find("path : \"first.rs\"").expect("first listed");
        let nested = expanded
            .find("path : \"nested/second.rs\"")
            .expect("nested listed");
        assert!(first < nested, "shallow paths are listed first");
        assert!(expanded.contains("include_str !"));
    }

    #[test]
    fn lele_rule_expands_impl_with_generated_accessors_and_consts() {
        let rule = syn::parse2::<RuleAttribute>(quote!(
            code = "LELE000",
            name = "lele_rule_fixture",
            category = Style,
            summary = "summary text",
            why = "why text",
            fix = "fix text",
        ))
        .expect("arguments parse");
        let expanded = rule
            .expand(quote!(
                #[rustfmt::skip]
                impl Rule for Fixture {
                    #[atomic_delegate(Fixture, Rule)]
                    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
                }
            ))
            .expect("impl expands")
            .to_string();
        assert!(expanded.contains("pub const NAME"), "{expanded}");
        assert!(expanded.contains("\"lele_rule_fixture\""), "{expanded}");
        assert!(expanded.contains("\"LELE000\""), "{expanded}");
        assert!(expanded.contains("Category :: Style"), "{expanded}");
        assert!(expanded.contains("\"summary text\""), "{expanded}");
        assert!(expanded.contains("\"why text\""), "{expanded}");
        assert!(expanded.contains("\"fix text\""), "{expanded}");
        assert!(expanded.contains("path : \"bad_example.rs\""), "{expanded}");
        assert!(
            expanded.contains("path : \"good_example.rs\""),
            "{expanded}"
        );
        assert!(expanded.contains("fn name (& self)"), "{expanded}");
        assert!(expanded.contains("Self :: NAME"), "{expanded}");
        assert!(expanded.contains("Self :: CODE"), "{expanded}");
        assert!(expanded.contains("Self :: DOC"), "{expanded}");
        assert!(expanded.contains("fn check"), "{expanded}");
        assert!(expanded.contains("fn register"), "{expanded}");
        assert!(expanded.contains("Box :: new (Fixture)"), "{expanded}");
        assert!(!expanded.contains("fn namespace"), "{expanded}");
    }

    #[test]
    fn lele_rule_injects_namespace_only_when_given() {
        let rule = syn::parse2::<RuleAttribute>(quote!(
            code = "LELE000",
            name = "lele_rule_fixture",
            category = Layout,
            summary = "s",
            why = "w",
            fix = "f",
            namespace = "lint",
        ))
        .expect("arguments parse");
        let expanded = rule
            .expand(quote!(
                impl Rule for Fixture {
                    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
                }
            ))
            .expect("impl expands")
            .to_string();
        assert!(expanded.contains("fn namespace (& self)"), "{expanded}");
        assert!(expanded.contains("\"lint\""), "{expanded}");
    }

    #[test]
    fn lele_rule_examples_argument_overrides_the_name_folder() {
        let rule = syn::parse2::<RuleAttribute>(quote!(
            code = "LELE000",
            name = "other_name",
            category = Types,
            summary = "s",
            why = "w",
            fix = "f",
            examples = "lele_rule_fixture",
        ))
        .expect("arguments parse");
        let expanded = rule
            .expand(quote!(
                impl Rule for Fixture {
                    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
                }
            ))
            .expect("impl expands")
            .to_string();
        assert!(expanded.contains("\"other_name\""), "{expanded}");
        assert!(expanded.contains("lele_rule_fixture/bad"), "{expanded}");
        assert!(expanded.contains("lele_rule_fixture/good"), "{expanded}");
    }

    #[test]
    fn lele_rule_rejects_an_unknown_argument() {
        let error = syn::parse2::<RuleAttribute>(quote!(bogus = "x"))
            .err()
            .expect("unknown argument is rejected");
        assert!(
            error
                .to_string()
                .contains("unknown `lele_rule` argument `bogus`"),
            "{error}"
        );
    }

    #[test]
    fn lele_rule_rejects_a_missing_required_argument() {
        let error = syn::parse2::<RuleAttribute>(quote!(
            code = "LELE000",
            name = "lele_rule_fixture",
            category = Style,
            summary = "s",
            why = "w",
        ))
        .err()
        .expect("missing fix is rejected");
        assert!(
            error
                .to_string()
                .contains("missing required argument `fix`"),
            "{error}"
        );
    }

    #[test]
    fn lele_rule_rejects_a_duplicate_argument() {
        let error = syn::parse2::<RuleAttribute>(quote!(code = "A", code = "B"))
            .err()
            .expect("duplicate code is rejected");
        assert!(
            error
                .to_string()
                .contains("duplicate `lele_rule` argument `code`"),
            "{error}"
        );
    }

    #[test]
    fn lele_rule_rejects_items_that_are_not_trait_impls() {
        let rule = syn::parse2::<RuleAttribute>(quote!(
            code = "LELE000",
            name = "lele_rule_fixture",
            category = Style,
            summary = "s",
            why = "w",
            fix = "f",
        ))
        .expect("arguments parse");
        let struct_error = rule
            .expand(quote!(
                pub struct Fixture;
            ))
            .expect_err("a struct is rejected");
        assert!(
            struct_error
                .to_string()
                .contains("must be applied to an `impl <Trait> for <Type>` block"),
            "{struct_error}"
        );
        let inherent_error = rule
            .expand(quote!(impl Fixture {}))
            .expect_err("an inherent impl is rejected");
        assert!(
            inherent_error
                .to_string()
                .contains("must be applied to an `impl <Trait> for <Type>` block"),
            "{inherent_error}"
        );
    }
}
