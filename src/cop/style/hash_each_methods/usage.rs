//! Unused-argument usage analysis: which of the block arguments the body
//! actually reads.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

use super::guards::{bytes, walk_descendants};

/// (value_used, key_used) — None when the block body is empty.
pub(super) fn usage(
    source: &SourceFile,
    block: Node<'_>,
    key: Node<'_>,
    value: Node<'_>,
) -> Option<(bool, bool)> {
    let statements = body_statements(block)?;
    let lvar_sources = body_lvars(source, &statements);
    // `*rest` block args read like their plain name.
    let used = |arg: Node<'_>| {
        let name = bytes(source, arg);
        let name = name.strip_prefix(b"*").unwrap_or(name);
        lvar_sources.iter().any(|s| *s == name)
    };
    Some((used(value), used(key)))
}

/// Named block-body statements (comments excluded); None when empty.
fn body_statements(block: Node<'_>) -> Option<Vec<Node<'_>>> {
    let mut cur = block.walk();
    let statements: Vec<Node<'_>> = block
        .children(&mut cur)
        .filter(|c| c.is_named() && c.kind() != "block_parameters" && c.kind() != "comment")
        .collect();
    (!statements.is_empty()).then_some(statements)
}

/// Sources read in the block body: identifiers, plus shorthand hash/kwargs
/// references (`{ x: }` — the parser sees `(lvar :x)` as the pair value).
/// The parser wraps multi-statement bodies in a `begin` node, so there the
/// statements themselves count as descendants; a single-statement body is
/// that statement and only its strict descendants are scanned.
fn body_lvars(source: &SourceFile, statements: &[Node<'_>]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut collect = |n: Node<'_>| {
        if n.kind() == "identifier" {
            out.push(node_bytes(source, n).to_vec());
        } else {
            shorthand_ref(source, n, &mut out);
        }
    };
    if statements.len() == 1 {
        walk_descendants(statements[0], &mut collect);
    } else {
        for stmt in statements {
            collect(*stmt);
            walk_descendants(*stmt, &mut collect);
        }
    }
    out
}

/// Shorthand hash/kwargs references: `{ x: }` / `foo(x:)` carry no value
/// field; the key name (minus `:`) reads like a local variable reference.
fn shorthand_ref(source: &SourceFile, n: Node<'_>, out: &mut Vec<Vec<u8>>) {
    if n.kind() != "pair" || n.child_by_field_name("value").is_some() {
        return;
    }
    let Some(k) = n
        .child_by_field_name("key")
        .filter(|k| k.kind() == "hash_key_symbol")
    else {
        return;
    };
    let mut name = node_bytes(source, k).to_vec();
    if name.last() == Some(&b':') {
        name.pop();
    }
    if !name.is_empty() {
        out.push(name);
    }
}
