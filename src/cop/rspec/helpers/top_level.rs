//! Top-level / enclosing example-group helpers for RSpec cops.

use tree_sitter::Node;

use super::{bare_rspec_call, call_block, is_group};
use crate::parse::source::SourceFile;

fn is_spec_group_call(source: &SourceFile, node: Node<'_>) -> bool {
    bare_rspec_call(source, node).is_some_and(is_group) && call_block(node).is_some()
}

/// True when `node` sits inside an RSpec example-group `do`/`{ }` block.
pub fn inside_spec_group(source: &SourceFile, node: Node<'_>) -> bool {
    let mut p = node.parent();
    while let Some(cur) = p {
        if matches!(cur.kind(), "do_block" | "block")
            && cur
                .parent()
                .is_some_and(|call| is_spec_group_call(source, call))
        {
            return true;
        }
        p = cur.parent();
    }
    false
}

fn named_code_children(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    (0..node.named_child_count() as u32)
        .filter_map(move |i| node.named_child(i).filter(|c| c.kind() != "comment"))
}

fn collect_top_level_groups<'a>(source: &SourceFile, node: Node<'a>) -> Vec<Node<'a>> {
    match node.kind() {
        "module" | "class" => node
            .child_by_field_name("body")
            .into_iter()
            .flat_map(named_code_children)
            .flat_map(|child| collect_top_level_groups(source, child))
            .collect(),
        "call" | "command" if is_spec_group_call(source, node) => vec![node],
        _ => Vec::new(),
    }
}

/// RuboCop `TopLevelGroup` roots under `program` (unwrap sole class/module).
pub fn top_level_groups<'a>(source: &SourceFile, program: Node<'a>) -> Vec<Node<'a>> {
    let stmts: Vec<_> = named_code_children(program).collect();
    match stmts.as_slice() {
        [only] => collect_top_level_groups(source, *only),
        _ => stmts
            .into_iter()
            .filter(|s| is_spec_group_call(source, *s))
            .collect(),
    }
}

fn enclosing_program(node: Node<'_>) -> Option<Node<'_>> {
    let mut p = node.parent();
    while let Some(cur) = p {
        if cur.kind() == "program" {
            return Some(cur);
        }
        p = cur.parent();
    }
    None
}

/// True when `node` is itself a top-level example/shared group call.
pub fn is_top_level_group(source: &SourceFile, node: Node<'_>) -> bool {
    enclosing_program(node).is_some_and(|prog| {
        top_level_groups(source, prog)
            .iter()
            .any(|g| g.id() == node.id())
    })
}

/// RuboCop `TopLevelGroup`: example/shared groups at the file root.
/// A sole top-level module/class is unwrapped; sibling statements are not.
pub fn node_in_top_level_group(source: &SourceFile, node: Node<'_>) -> bool {
    enclosing_program(node).is_some_and(|prog| {
        top_level_groups(source, prog)
            .iter()
            .any(|g| node.start_byte() >= g.start_byte() && node.end_byte() <= g.end_byte())
    })
}
