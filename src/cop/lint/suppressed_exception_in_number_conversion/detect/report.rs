//! Suggested-replacement text for Lint/SuppressedExceptionInNumberConversion.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_text};
use crate::parse::source::SourceFile;

/// The `Integer(arg, exception: false)` replacement this cop suggests.
pub(super) fn prefer_text(source: &SourceFile, call: Node<'_>) -> String {
    let out = conversion_call_text(source, call);
    match call_receiver(call) {
        Some(recv) => format!(
            "{}{}{}",
            node_text(source, recv),
            receiver_dot(source, call),
            out
        ),
        None => out,
    }
}

fn conversion_call_text(source: &SourceFile, call: Node<'_>) -> String {
    let name = String::from_utf8_lossy(call_method_name(source, call).unwrap_or(b"")).into_owned();
    let mut parts: Vec<String> = argument_nodes(call)
        .iter()
        .map(|a| node_text(source, *a))
        .collect();
    parts.push("exception: false".to_string());
    format!("{name}({})", parts.join(", "))
}

/// `&.` or `.` between receiver and method.
fn receiver_dot(source: &SourceFile, call: Node<'_>) -> String {
    call.children(&mut call.walk())
        .find(|c| !c.is_named() && c.kind() == ".")
        .map(|c| node_text(source, c))
        .unwrap_or_else(|| ".".to_string())
}

/// `begin` form: the reference replaces the whole kwbegin; a bare
/// do-block rescue covers body-start through the rescue clause.
pub(super) fn offense_span(parent: Node<'_>, body: Node<'_>, rescue_node: Node<'_>) -> (usize, usize) {
    if parent.kind() == "begin" {
        (parent.start_byte(), parent.end_byte())
    } else {
        (body.start_byte(), rescue_node.end_byte())
    }
}
