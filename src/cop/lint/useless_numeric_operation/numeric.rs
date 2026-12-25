//! Operand extraction for Lint/UselessNumericOperation: operator selectors
//! and integer arguments.

use tree_sitter::Node;

use super::OPERATORS;
use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

/// Operator node text of a `binary` node.
pub(super) fn binary_operator<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| {
            !c.is_named() && OPERATORS.contains(&&source.as_bytes()[c.start_byte()..c.end_byte()])
        })
        .map(|c| &source.as_bytes()[c.start_byte()..c.end_byte()])
}

/// Anonymous `+=`-style token of an `operator_assignment` node.
pub(super) fn abbreviated_operator<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<&'a [u8]> {
    let mut cur = node.walk();
    let operation_node = node
        .children(&mut cur)
        .find(|c| !c.is_named() && c.kind().ends_with('=') && c.kind() != "=")?;
    Some(&source.as_bytes()[operation_node.start_byte()..operation_node.end_byte()])
}

/// Numeric value of an `integer` literal (ignoring underscores).
pub(super) fn int_value(source: &SourceFile, node: Node<'_>) -> Option<u64> {
    if node.kind() != "integer" {
        return None;
    }
    let text: String = String::from_utf8_lossy(node_bytes(source, node))
        .chars()
        .filter(|&c| c != '_')
        .collect();
    text.parse().ok()
}

/// The single argument of a one-argument call.
pub(super) fn sole_argument(node: Node<'_>) -> Option<Node<'_>> {
    let args = node.child_by_field_name("arguments")?;
    let mut cur = args.walk();
    let mut arguments = args.named_children(&mut cur);
    let arg = arguments.next()?;
    arguments.next().is_none().then_some(arg)
}
