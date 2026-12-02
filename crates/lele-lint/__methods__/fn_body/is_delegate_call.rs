use crate::FnBody;

pub fn is_delegate_call(block: FnBody) -> bool {
    let Some(segments) = block.single_path_call_segments() else {
        return false;
    };
    if segments.len() < 3 {
        return false;
    }
    if matches!(segments.first().map(String::as_str), Some("Self" | "self")) {
        return false;
    }
    segments
        .iter()
        .rev()
        .skip(1)
        .any(|segment| segment.as_str() == "methods")
}

#[cfg(test)]
mod tests {
    use super::is_delegate_call;
    use crate::FnBody;
    use syn::Block;

    #[test]
    fn test_usage() {
        let delegate: Block =
            syn::parse_str("{ crate::methods::player::heal(self, amount) }").unwrap();
        assert!(is_delegate_call(FnBody(&delegate)));

        let methods_path: Block = syn::parse_str("{ methods::player::heal(self) }").unwrap();
        assert!(is_delegate_call(FnBody(&methods_path)));

        let constructor: Block = syn::parse_str("{ config_new::new() }").unwrap();
        assert!(!is_delegate_call(FnBody(&constructor)));

        let no_arguments: Block = syn::parse_str("{ helpers::now() }").unwrap();
        assert!(!is_delegate_call(FnBody(&no_arguments)));

        let domain_builder: Block = syn::parse_str("{ rules::has_priority(self) }").unwrap();
        assert!(!is_delegate_call(FnBody(&domain_builder)));

        let generated: Block =
            syn::parse_str("{ crate::methods::arg_id::has_priority(self) }").unwrap();
        assert!(is_delegate_call(FnBody(&generated)));

        let std_call: Block = syn::parse_str("{ std::mem::take(&mut self.unanswered) }").unwrap();
        assert!(!is_delegate_call(FnBody(&std_call)));

        let core_call: Block = syn::parse_str("{ core::mem::swap(a, b) }").unwrap();
        assert!(!is_delegate_call(FnBody(&core_call)));

        let primitive: Block = syn::parse_str("{ u64::from(self.count) }").unwrap();
        assert!(!is_delegate_call(FnBody(&primitive)));

        let wrapper: Block = syn::parse_str("{ Wrapper::from(self) }").unwrap();
        assert!(!is_delegate_call(FnBody(&wrapper)));

        let self_call: Block = syn::parse_str("{ Self::base(self.hits) }").unwrap();
        assert!(!is_delegate_call(FnBody(&self_call)));

        let struct_lit: Block = syn::parse_str("{ Self { x: 1 } }").unwrap();
        assert!(!is_delegate_call(FnBody(&struct_lit)));

        let with_let: Block = syn::parse_str("{ let a = 1; Foo { x: a } }").unwrap();
        assert!(!is_delegate_call(FnBody(&with_let)));
    }
}
