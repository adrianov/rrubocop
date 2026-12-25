//! Sibling/visibility analysis for Style/AccessorGrouping.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

const MODIFIERS: &[&[u8]] = &[b"private", b"protected", b"public", b"module_function"];
const ACCESSOR_METHODS: &[&[u8]] = &[b"attr", b"attr_reader", b"attr_writer", b"attr_accessor"];

/// Reference `class_send_elements` — the send nodes inside the scope body.
pub(crate) fn class_send_elements(scope: Node<'_>) -> Vec<Node<'_>> {
    match body_statement(scope) {
        Some(body) if body.kind() == "body_statement" => named_children_of(body),
        Some(body) => vec![body],
        None => Vec::new(),
    }
}

pub(crate) fn body_statement(scope: Node<'_>) -> Option<Node<'_>> {
    scope.child_by_field_name("body")
}

fn named_children_of(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.children(&mut cur).filter(|c| c.is_named()).collect()
}

pub(crate) fn is_attribute_accessor(source: &SourceFile, node: Node<'_>) -> bool {
    is_accessor_call(source, node, ACCESSOR_METHODS)
}

fn is_accessor_call(source: &SourceFile, node: Node<'_>, methods: &[&[u8]]) -> bool {
    let kind = node.kind();
    (kind == "call" || kind == "command")
        && call_receiver(node).is_none()
        && matches!(call_method_name(source, node), Some(n) if methods.contains(&n))
}

fn is_bare_modifier(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        // A bare modifier on its own line parses as a plain `identifier`.
        "identifier" => MODIFIERS.contains(&node_bytes(source, node)),
        "call" | "command" => {
            call_receiver(node).is_none()
                && matches!(
                    call_method_name(source, node),
                    Some(n) if MODIFIERS.contains(&n)
                )
                && argument_nodes(node).is_empty()
        }
        _ => false,
    }
}

/// Method-name bytes for calls and bare `identifier` modifiers.
fn modifier_name<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    match node.kind() {
        "identifier" => Some(node_bytes(source, node)),
        _ => call_method_name(source, node),
    }
}

/// Visibility in effect for `node`: name of the last bare modifier before it.
fn visibility_of<'a>(source: &'a SourceFile, node: Node<'_>, siblings: &[Node<'_>]) -> &'a [u8] {
    for s in siblings.iter().rev() {
        if s.start_byte() >= node.start_byte() {
            continue;
        }
        if is_bare_modifier(source, *s) {
            return modifier_name(source, *s).unwrap_or(b"public");
        }
    }
    b"public"
}

/// Number of siblings groupable with `node` under the grouped style.
pub(crate) fn groupable_count(
    source: &SourceFile,
    node: Node<'_>,
    body: Node<'_>,
    name: &[u8],
) -> usize {
    let siblings = named_children_of(body);
    siblings
        .iter()
        .filter(|s| groupable_sibling(source, **s, node, &siblings, name))
        .count()
}

fn groupable_sibling<'a>(
    source: &SourceFile,
    sibling: Node<'a>,
    node: Node<'a>,
    siblings: &[Node<'a>],
    name: &[u8],
) -> bool {
    same_accessor(source, sibling, name)
        && same_visibility(source, sibling, node, siblings)
        && groupable_accessor(source, sibling, siblings)
        && !previous_line_comment(source, sibling)
}

fn same_accessor(source: &SourceFile, sibling: Node<'_>, name: &[u8]) -> bool {
    is_attribute_accessor(source, sibling) && call_method_name(source, sibling) == Some(name)
}

fn same_visibility<'a>(
    source: &'a SourceFile,
    sibling: Node<'a>,
    node: Node<'a>,
    siblings: &[Node<'a>],
) -> bool {
    visibility_of(source, sibling, siblings) == visibility_of(source, node, siblings)
}

fn previous_sibling<'a>(node: Node<'a>, siblings: &[Node<'a>]) -> Option<Node<'a>> {
    siblings
        .iter()
        .rev()
        .find(|s| s.end_byte() <= node.start_byte() && s.id() != node.id())
        .copied()
}

fn groupable_accessor<'a>(source: &SourceFile, node: Node<'a>, siblings: &[Node<'a>]) -> bool {
    let Some(prev) = previous_expression(node, siblings) else {
        return true;
    };
    if !matches!(prev.kind(), "call" | "command") {
        return true;
    }
    if rbs_annotated(source, prev) {
        return false;
    }
    if is_attribute_accessor(source, prev) || is_bare_modifier(source, prev) {
        return true;
    }
    separated_by_blank_line(source, prev, node)
}

/// Immediate previous expression, unwrapping a Sorbet `sig { ... }` block.
fn previous_expression<'a>(node: Node<'a>, siblings: &[Node<'a>]) -> Option<Node<'a>> {
    let mut prev = previous_sibling(node, siblings)?;
    if matches!(prev.kind(), "block" | "do_block") {
        let mut cur = prev.walk();
        if let Some(inner) = prev.children(&mut cur).find(|c| c.kind() == "call") {
            prev = inner;
        }
    }
    Some(prev)
}

/// RBS::Inline `#:` annotation on the same line as the previous expression.
fn rbs_annotated(source: &SourceFile, prev: Node<'_>) -> bool {
    let line = source.offset_to_line_col(prev.start_byte()).0;
    source
        .line_text(line)
        .and_then(|text| text.rfind('#'))
        .is_some_and(|idx| source.line_text(line).unwrap()[idx..].starts_with("#:"))
}

fn separated_by_blank_line(source: &SourceFile, prev: Node<'_>, node: Node<'_>) -> bool {
    let prev_line = source.offset_to_line_col(prev.start_byte()).0;
    let node_line = source.offset_to_line_col(node.start_byte()).0;
    node_line - prev_line > 1
}

fn previous_line_comment(source: &SourceFile, node: Node<'_>) -> bool {
    let line = source.offset_to_line_col(node.start_byte()).0;
    source
        .line_text(line.saturating_sub(1))
        .is_some_and(|t| t.trim_start().starts_with('#'))
}
