//! Autocorrect edits for old validation macros.

use tree_sitter::Node;

use super::macros::validate_type;
use crate::cop::shared::{argument_nodes, node_text};
use crate::parse::source::SourceFile;

fn last_is_literalish(node: Node<'_>) -> bool {
    let Some(last) = argument_nodes(node).last().copied() else {
        return false;
    };
    matches!(
        last.kind(),
        "simple_symbol"
            | "string"
            | "integer"
            | "float"
            | "true"
            | "false"
            | "nil"
            | "hash"
            | "array"
            | "splat_argument"
    ) || (matches!(last.kind(), "call" | "command")
        && last
            .child_by_field_name("method")
            .or_else(|| last.child_by_field_name("name"))
            .is_some())
}

fn last_hash_edit(source: &SourceFile, last: Node<'_>, vtype: &str) -> (usize, usize, String) {
    let braced = node_text(source, last);
    let replacement = if braced.starts_with('{') {
        format!("{vtype}: {braced}")
    } else {
        format!("{vtype}: {{ {braced} }}")
    };
    (last.start_byte(), last.end_byte(), replacement)
}

pub(super) fn autocorrect_edits(
    source: &SourceFile,
    node: Node<'_>,
    meth: Node<'_>,
    current: &str,
) -> Vec<(usize, usize, String)> {
    if !last_is_literalish(node) {
        return Vec::new();
    }
    let vtype = validate_type(current);
    let last = *argument_nodes(node).last().unwrap();
    let mut edits = vec![(
        meth.start_byte(),
        meth.end_byte(),
        "validates".to_string(),
    )];
    if last.kind() == "hash" {
        edits.push(last_hash_edit(source, last, vtype));
    } else {
        edits.push((
            last.end_byte(),
            last.end_byte(),
            format!(", {vtype}: true"),
        ));
    }
    edits
}
