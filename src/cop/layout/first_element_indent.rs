//! Shared first-element / closer indentation for multiline `[` / `{` literals.

use tree_sitter::Node;

use crate::cop::layout::report;
use crate::cop::shared;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub(crate) fn report_at(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    expected: usize,
    message: String,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let actual = shared::node_col(source, node);
    if actual == expected {
        return;
    }
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message);
    if let Some(corr) = corrections
        && report::shift_lines(
            cop,
            source,
            node,
            expected as isize - actual as isize,
            |_| false,
            corr,
        )
    {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

pub(crate) fn code_before(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(start) = source.line_start(shared::node_line(source, node)) else {
        return false;
    };
    source.as_bytes()[start..node.start_byte()]
        .iter()
        .any(|b| !b.is_ascii_whitespace())
}

fn end_line(source: &SourceFile, node: Node<'_>) -> usize {
    source
        .offset_to_line_col(node.end_byte().saturating_sub(1))
        .0
}

fn next_sibling<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let parent = node.parent()?;
    let mut cur = parent.walk();
    let mut seen = false;
    for child in parent.named_children(&mut cur) {
        if child.kind() == "comment" {
            continue;
        }
        if seen {
            return Some(child);
        }
        if child.id() == node.id() {
            seen = true;
        }
    }
    None
}

fn key_value_same_line(source: &SourceFile, pair: Node<'_>) -> bool {
    let Some(key) = pair.child_by_field_name("key") else {
        return false;
    };
    let Some(value) = pair.child_by_field_name("value") else {
        return false;
    };
    shared::node_line(source, key) == shared::node_line(source, value)
}

/// Column of a parent hash key when this literal is a same-line value with a
/// sibling pair beginning on a later line (RuboCop `:parent_hash_key`).
pub(crate) fn parent_key_col(source: &SourceFile, node: Node<'_>) -> Option<usize> {
    let pair = node.parent().filter(|p| p.kind() == "pair")?;
    if !key_value_same_line(source, pair) {
        return None;
    }
    let sib = next_sibling(pair)?;
    (end_line(source, pair) < shared::node_line(source, sib))
        .then_some(shared::node_col(source, pair))
}

fn method_call_args(source: &SourceFile, args: Node<'_>) -> bool {
    let Some(call) = args.parent().filter(|p| p.kind() == "call") else {
        return false;
    };
    // `super(` is not a send, so RuboCop keeps the line-start indent.
    call.child_by_field_name("method")
        .is_none_or(|m| shared::node_bytes(source, m) != b"super")
}

fn is_send(node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command" | "command_call")
}

fn paren_on_line(source: &SourceFile, node: Node<'_>, line: usize) -> Option<usize> {
    if node.kind() != "argument_list" || !method_call_args(source, node) {
        return None;
    }
    let mut cur = node.walk();
    let paren = node
        .children(&mut cur)
        .find(|c| !c.is_named() && c.kind() == "(")?;
    (shared::node_line(source, paren) == line).then_some(shared::node_col(source, paren))
}

/// RuboCop `each_argument_node`: opener on the same line as `(`; nested sends
/// keep line-start indent (e.g. `{}.to_json`).
pub(crate) fn paren_col(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<usize> {
    if config.get_bool("FixedArgumentIndentation", false) {
        return None;
    }
    let open_line = shared::node_line(source, node);
    let mut cur = node.parent();
    while let Some(n) = cur {
        if is_send(n) {
            return None;
        }
        if let Some(col) = paren_on_line(source, n, open_line) {
            return Some(col);
        }
        cur = n.parent();
    }
    None
}
