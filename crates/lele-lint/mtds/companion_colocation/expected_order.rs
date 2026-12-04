use std::collections::BTreeSet;

pub fn expected_order(host_file: &syn::File, host: &str, present: &[String]) -> Vec<String> {
    fn recursion(ty: &syn::Type, out: &mut Vec<String>) {
        match ty {
            syn::Type::Path(typed) => {
                if let Some(last) = typed.path.segments.last() {
                    out.push(last.ident.to_string());
                }
                for segment in &typed.path.segments {
                    if let syn::PathArguments::AngleBracketed(args) = &segment.arguments {
                        for arg in &args.args {
                            if let syn::GenericArgument::Type(inner) = arg {
                                recursion(inner, out);
                            }
                        }
                    }
                }
            }
            syn::Type::Reference(reference) => recursion(&reference.elem, out),
            syn::Type::Paren(parenthesized) => recursion(&parenthesized.elem, out),
            syn::Type::Slice(slice) => recursion(&slice.elem, out),
            syn::Type::Array(array) => recursion(&array.elem, out),
            syn::Type::Ptr(pointer) => recursion(&pointer.elem, out),
            syn::Type::Group(group) => recursion(&group.elem, out),
            _ => {}
        }
    }

    let mut mentioned: Vec<String> = Vec::new();
    for item in &host_file.items {
        match item {
            syn::Item::Struct(struct_item) if struct_item.ident == host => {
                for field in struct_item.fields.iter() {
                    recursion(&field.ty, &mut mentioned);
                }
            }
            syn::Item::Enum(enum_item) if enum_item.ident == host => {
                for variant in &enum_item.variants {
                    for field in variant.fields.iter() {
                        recursion(&field.ty, &mut mentioned);
                    }
                }
            }
            _ => {}
        }
    }
    let present_set: BTreeSet<&String> = present.iter().collect();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    mentioned
        .into_iter()
        .filter(|name| present_set.contains(name) && seen.insert(name.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::expected_order;

    #[test]
    fn test_usage() {
        let file: syn::File =
            syn::parse_str("pub struct Host { alpha: Alpha, beta: Beta }").unwrap();
        let present = [String::from("Beta"), String::from("Alpha")];
        assert_eq!(
            expected_order(&file, "Host", &present),
            vec![String::from("Alpha"), String::from("Beta")]
        );
    }

    #[test]
    fn test_usage_enum_variants_set_the_order() {
        let file: syn::File =
            syn::parse_str("pub enum Host { First(Alpha), Second { beta: Beta } }").unwrap();
        let present = [String::from("Beta"), String::from("Alpha")];
        assert_eq!(
            expected_order(&file, "Host", &present),
            vec![String::from("Alpha"), String::from("Beta")]
        );
    }

    #[test]
    fn test_usage_nested_generics_mention_inner_types() {
        let file: syn::File =
            syn::parse_str("pub struct Host { grouped: Vec<Alpha>, boxed: Option<Beta> }").unwrap();
        let present = [String::from("Beta"), String::from("Alpha")];
        assert_eq!(
            expected_order(&file, "Host", &present),
            vec![String::from("Alpha"), String::from("Beta")]
        );
    }

    #[test]
    fn test_usage_names_outside_the_file_are_dropped() {
        let file: syn::File = syn::parse_str("pub struct Host { alpha: Alpha }").unwrap();
        let present = [String::from("Alpha"), String::from("Elsewhere")];
        assert_eq!(
            expected_order(&file, "Host", &present),
            vec![String::from("Alpha")]
        );
    }

    #[test]
    fn test_usage_unknown_host_has_no_order() {
        let file: syn::File = syn::parse_str("pub struct Other { alpha: Alpha }").unwrap();
        let present = [String::from("Alpha")];
        assert_eq!(
            expected_order(&file, "Host", &present),
            Vec::<String>::new()
        );
    }
}
