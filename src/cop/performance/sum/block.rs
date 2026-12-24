//! `reduce { |acc, elem| acc + elem }` detection for Performance/Sum.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, method_node, named_kids, node_bytes, node_text,
};
use crate::parse::source::SourceFile;

use super::good_sum;
use crate::cop::performance::util::{block_of, sole_stmt, Hit};

fn two_params<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<(&'a [u8], &'a [u8])> {
    let params = block.child_by_field_name("parameters")?;
    let ids: Vec<_> = named_kids(params)
        .into_iter()
        .filter(|p| p.kind() == "identifier")
        .collect();
    let [acc, elem] = ids.as_slice() else {
        return None;
    };
    Some((node_bytes(source, *acc), node_bytes(source, *elem)))
}

fn plus_operands(source: &SourceFile, stmt: Node<'_>, acc: &[u8], elem: &[u8]) -> Option<()> {
    let (left, right) = plus_sides(source, stmt)?;
    swapped_pair(left, right, acc, elem)
}

fn plus_sides<'a>(source: &'a SourceFile, stmt: Node<'_>) -> Option<(&'a [u8], &'a [u8])> {
    (stmt.kind() == "binary").then_some(())?;
    (node_bytes(source, stmt.child_by_field_name("operator")?) == b"+").then_some(())?;
    Some((
        node_bytes(source, stmt.child_by_field_name("left")?),
        node_bytes(source, stmt.child_by_field_name("right")?),
    ))
}

fn swapped_pair(left: &[u8], right: &[u8], acc: &[u8], elem: &[u8]) -> Option<()> {
    ((left == acc && right == elem) || (left == elem && right == acc)).then_some(())
}

fn plus_block<'a>(
    source: &'a SourceFile,
    block: Node<'a>,
) -> Option<(&'a [u8], &'a [u8], Node<'a>)> {
    let (acc, elem) = two_params(source, block)?;
    let stmt = sole_stmt(block)?;
    plus_operands(source, stmt, acc, elem)?;
    Some((acc, elem, stmt))
}

fn block_bad(source: &SourceFile, method: &[u8], init: &Option<String>, acc: &[u8], elem: &[u8], stmt: Node<'_>) -> String {
    let args = init.as_ref().map(|v| format!("({v})")).unwrap_or_default();
    format!(
        "{}{args} {{ |{}, {}| {} }}",
        String::from_utf8_lossy(method),
        String::from_utf8_lossy(acc),
        String::from_utf8_lossy(elem),
        node_text(source, stmt)
    )
}

pub(super) fn offense_block(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let method = call_method_name(source, node)?;
    matches!(method, b"inject" | b"reduce").then_some(())?;
    let block = block_of(node)?;
    let (acc, elem, stmt) = plus_block(source, block)?;
    block_hit(source, node, method, block, acc, elem, stmt)
}

fn block_hit(
    source: &SourceFile,
    node: Node<'_>,
    method: &[u8],
    block: Node<'_>,
    acc: &[u8],
    elem: &[u8],
    stmt: Node<'_>,
) -> Option<Hit> {
    let start = method_node(node)?.start_byte();
    let (good, msg) = block_msg(source, node, method, acc, elem, stmt);
    Some(Hit::new(start, block.end_byte(), msg).edit(start, block.end_byte(), good))
}

fn block_msg(
    source: &SourceFile,
    node: Node<'_>,
    method: &[u8],
    acc: &[u8],
    elem: &[u8],
    stmt: Node<'_>,
) -> (String, String) {
    let init = argument_nodes(node).first().map(|a| node_text(source, *a));
    let good = good_sum(init.as_deref());
    let bad = block_bad(source, method, &init, acc, elem, stmt);
    (good.clone(), format!("Use `{good}` instead of `{bad}`."))
}
