//! Block / group statement lists for RSpec cops.

use tree_sitter::Node;

pub fn group_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .filter(|c| c.kind() != "comment")
            .collect()
    } else {
        vec![body]
    }
}

pub fn block_inner(block: Node<'_>) -> Option<Node<'_>> {
    block.child_by_field_name("body").or_else(|| {
        let mut cur = block.walk();
        block
            .named_children(&mut cur)
            .find(|c| matches!(c.kind(), "body_statement" | "block_body" | "statements"))
    })
}