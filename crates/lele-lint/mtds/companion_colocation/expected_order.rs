use std::collections::BTreeMap;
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

    let present_set: BTreeSet<&String> = present.iter().collect();
    let mut type_names: Vec<String> = vec![host.to_owned()];
    for name in present {
        if !type_names.contains(name) {
            type_names.push(name.clone());
        }
    }
    let mut mentions_by_type: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for type_name in &type_names {
        let mut mentioned: Vec<String> = Vec::new();
        for item in &host_file.items {
            match item {
                syn::Item::Struct(struct_item) if struct_item.ident == type_name.as_str() => {
                    for field in struct_item.fields.iter() {
                        recursion(&field.ty, &mut mentioned);
                    }
                }
                syn::Item::Enum(enum_item) if enum_item.ident == type_name.as_str() => {
                    for variant in &enum_item.variants {
                        for field in variant.fields.iter() {
                            recursion(&field.ty, &mut mentioned);
                        }
                    }
                }
                _ => {}
            }
        }
        for item in &host_file.items {
            let syn::Item::Impl(impl_item) = item else {
                continue;
            };
            if impl_item.trait_.is_some() {
                continue;
            }
            let syn::Type::Path(self_type) = &*impl_item.self_ty else {
                continue;
            };
            if self_type
                .path
                .segments
                .last()
                .is_none_or(|segment| segment.ident != type_name.as_str())
            {
                continue;
            }
            for impl_method in &impl_item.items {
                let syn::ImplItem::Fn(method) = impl_method else {
                    continue;
                };
                for generic_param in &method.sig.generics.params {
                    match generic_param {
                        syn::GenericParam::Type(type_param) => {
                            for bound in &type_param.bounds {
                                if let syn::TypeParamBound::Trait(trait_bound) = bound {
                                    let bound_type = syn::Type::Path(syn::TypePath {
                                        qself: None,
                                        path: trait_bound.path.clone(),
                                    });
                                    recursion(&bound_type, &mut mentioned);
                                }
                            }
                            if let Some(default) = &type_param.default {
                                recursion(default, &mut mentioned);
                            }
                        }
                        syn::GenericParam::Const(const_param) => {
                            recursion(&const_param.ty, &mut mentioned)
                        }
                        syn::GenericParam::Lifetime(_) => {}
                    }
                }
                for input in &method.sig.inputs {
                    match input {
                        syn::FnArg::Typed(typed) => recursion(&typed.ty, &mut mentioned),
                        syn::FnArg::Receiver(receiver) => recursion(&receiver.ty, &mut mentioned),
                    }
                }
                if let syn::ReturnType::Type(_, output) = &method.sig.output {
                    recursion(output, &mut mentioned);
                }
                if let Some(where_clause) = &method.sig.generics.where_clause {
                    for predicate in &where_clause.predicates {
                        if let syn::WherePredicate::Type(predicate_type) = predicate {
                            recursion(&predicate_type.bounded_ty, &mut mentioned);
                            for bound in &predicate_type.bounds {
                                if let syn::TypeParamBound::Trait(trait_bound) = bound {
                                    let bound_type = syn::Type::Path(syn::TypePath {
                                        qself: None,
                                        path: trait_bound.path.clone(),
                                    });
                                    recursion(&bound_type, &mut mentioned);
                                }
                            }
                        }
                    }
                }
            }
        }
        mentions_by_type.insert(type_name.clone(), mentioned);
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut ordered: Vec<String> = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    if let Some(host_mentions) = mentions_by_type.get(host) {
        for name in host_mentions.iter().rev() {
            if present_set.contains(name) {
                stack.push(name.clone());
            }
        }
    }
    while let Some(name) = stack.pop() {
        if !seen.insert(name.clone()) {
            continue;
        }
        ordered.push(name.clone());
        if let Some(own_mentions) = mentions_by_type.get(&name) {
            for next in own_mentions.iter().rev() {
                if present_set.contains(next) && !seen.contains(next) {
                    stack.push(next.clone());
                }
            }
        }
    }
    ordered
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

    #[test]
    fn test_usage_signature_only_companions_follow_first_appearance() {
        let file: syn::File = syn::parse_str(
            "pub struct Host;\nimpl Host { pub fn make(&self) -> Beta { todo!() } pub fn other(&self, alpha: Alpha) -> Alpha { todo!() } }",
        )
        .unwrap();
        let present = [String::from("Alpha"), String::from("Beta")];
        assert_eq!(
            expected_order(&file, "Host", &present),
            vec![String::from("Beta"), String::from("Alpha")]
        );
    }

    #[test]
    fn test_usage_field_mentions_come_before_signature_mentions() {
        let file: syn::File = syn::parse_str(
            "impl Host { pub fn make(&self) -> Beta { todo!() } }\npub struct Host { alpha: Alpha }",
        )
        .unwrap();
        let present = [String::from("Beta"), String::from("Alpha")];
        assert_eq!(
            expected_order(&file, "Host", &present),
            vec![String::from("Alpha"), String::from("Beta")]
        );
    }

    #[test]
    fn test_usage_signature_companions_are_followed_by_their_own_signature_companions() {
        let file: syn::File = syn::parse_str(
            "pub struct Host;\nimpl Host { pub fn more(&self) -> CostChange { todo!() } }\nimpl CostChange { pub fn to(&self) -> CostChanges { todo!() } }",
        )
        .unwrap();
        let present = [String::from("CostChanges"), String::from("CostChange")];
        assert_eq!(
            expected_order(&file, "Host", &present),
            vec![String::from("CostChange"), String::from("CostChanges")]
        );
    }

    #[test]
    fn test_usage_field_companions_are_followed_by_their_own_field_companions() {
        let file: syn::File =
            syn::parse_str("pub struct Host { middle: Middle }\npub struct Middle { leaf: Leaf }")
                .unwrap();
        let present = [String::from("Leaf"), String::from("Middle")];
        assert_eq!(
            expected_order(&file, "Host", &present),
            vec![String::from("Middle"), String::from("Leaf")]
        );
    }

    #[test]
    fn test_usage_trait_impl_signatures_do_not_set_the_order() {
        let file: syn::File = syn::parse_str(
            "pub struct Host;\npub trait Tr { fn make(&self) -> Beta; }\nimpl Tr for Host { fn make(&self) -> Beta { todo!() } }\nimpl Host { pub fn other(&self) -> Alpha { todo!() } }",
        )
        .unwrap();
        let present = [String::from("Beta"), String::from("Alpha")];
        assert_eq!(
            expected_order(&file, "Host", &present),
            vec![String::from("Alpha")]
        );
    }
}
