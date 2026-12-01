use syn::visit::Visit;

use crate::fn_body::branching_finder::BranchingFinder;

pub fn block_has_branching(block: &syn::Block) -> bool {
    let mut finder = BranchingFinder::default();
    finder.visit_block(block);
    *finder
}

#[cfg(test)]
mod tests {
    use super::block_has_branching;

    #[test]
    fn test_usage() {
        let plain: syn::Block = syn::parse_quote! {{ *counter += 1; }};
        assert!(!block_has_branching(&plain));
        let branching: syn::Block = syn::parse_quote! {{ if *counter < 10 { *counter += 1; } }};
        assert!(block_has_branching(&branching));
    }
}
