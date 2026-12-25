//! Branch-swap corrections and condition-text inversion for NegatedIfElseCondition.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::style::negated_if_else_condition::direct_else_child;
use crate::correction::Correction;
use crate::parse::source::SourceFile;

pub(super) fn swap_branch_corrections(
    corrections: &mut Vec<Correction>,
    source: &SourceFile,
    node: Node<'_>,
    cop_name: &'static str,
) {
    if node.kind() == "conditional" {
        swap_ternary(corrections, source, node, cop_name);
    } else {
        swap_if_else(corrections, source, node, cop_name);
    }
}

pub(super) fn invert_condition_text(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "unary" => invert_unary(source, node),
        "binary" => invert_binary(source, node),
        _ => None,
    }
}

fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

fn text_or_empty(source: &SourceFile, range: Option<std::ops::Range<usize>>) -> String {
    range
        .and_then(|r| source.as_bytes().get(r))
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .unwrap_or_default()
}

fn swap_pair(
    corrections: &mut Vec<Correction>,
    (a_start, a_end, a_rep): (usize, usize, String),
    (b_start, b_end, b_rep): (usize, usize, String),
    cop_name: &'static str,
) {
    corrections.push(Correction {
        start: a_start,
        end: a_end,
        replacement: a_rep,
        cop_name,
        cop_index: 0,
    });
    corrections.push(Correction {
        start: b_start,
        end: b_end,
        replacement: b_rep,
        cop_name,
        cop_index: 0,
    });
}

fn end_keyword<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(usize, usize)> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| node_bytes(source, *c) == b"end")
        .map(|c| (c.start_byte(), c.end_byte()))
}

fn swap_ternary(
    corrections: &mut Vec<Correction>,
    source: &SourceFile,
    node: Node<'_>,
    cop_name: &'static str,
) {
    let (Some(consequence), Some(alternative)) = (
        node.child_by_field_name("consequence"),
        node.child_by_field_name("alternative"),
    ) else {
        return;
    };
    let cons = text(source, consequence);
    let alt = text(source, alternative);
    swap_pair(
        corrections,
        (consequence.start_byte(), consequence.end_byte(), alt),
        (alternative.start_byte(), alternative.end_byte(), cons),
        cop_name,
    );
}

fn swap_if_else(
    corrections: &mut Vec<Correction>,
    source: &SourceFile,
    node: Node<'_>,
    cop_name: &'static str,
) {
    let Some(else_node) = direct_else_child(node) else {
        return;
    };
    let Some((end_start, end_end)) = end_keyword(source, node) else {
        return;
    };
    let cond_end = node
        .child_by_field_name("condition")
        .map_or(node.start_byte(), |c| c.end_byte());
    let then_text = text_or_empty(source, Some(cond_end..else_node.start_byte()));
    let else_text = text_or_empty(source, Some(else_node.end_byte()..end_start));
    swap_pair(
        corrections,
        (cond_end, else_node.start_byte(), else_text),
        (else_node.end_byte(), end_end, then_text),
        cop_name,
    );
}

fn invert_unary(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let operand = node.child_by_field_name("operand")?;
    Some(text(source, operand))
}

fn invert_binary(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let op = node.child_by_field_name("operator")?;
    let inverted = match node_bytes(source, op) {
        b"!=" => "==".to_string(),
        _ => "=~".to_string(),
    };
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    Some(format!(
        "{} {inverted} {}",
        text(source, left),
        text(source, right)
    ))
}
