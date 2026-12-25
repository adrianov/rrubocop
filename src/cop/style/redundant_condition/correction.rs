//! Corrective edit computation for Style/RedundantCondition.

use tree_sitter::Node;

use crate::parse::source::SourceFile;

use super::branches::branches;
use super::question_colon;
use super::sources::make_ternary_form;

/// One corrective edit: (start, end, replacement).
pub(crate) type Edit = (usize, usize, String);

pub(crate) fn correct(
    source: &SourceFile,
    node: Node<'_>,
    condition: Node<'_>,
    if_br: Node<'_>,
    else_br: Node<'_>,
    ternary: bool,
    method_form: bool,
) -> Vec<Edit> {
    if ternary && !method_form {
        return ternary_edits(source, else_br, node);
    }
    vec![whole_span_edit(source, node, condition, if_br, else_br)]
}

/// `cond ? a : b` becomes `cond || b` (plus range parenthesization).
fn ternary_edits(source: &SourceFile, else_br: Node<'_>, node: Node<'_>) -> Vec<Edit> {
    let mut edits = Vec::new();
    if let Some((q, colon)) = question_colon(node) {
        edits.push((q.start_byte(), colon.end_byte(), "||".to_string()));
    }
    if matches!(else_br.kind(), "irange" | "erange") {
        let src = super::branches::src_of(source, else_br);
        edits.push((else_br.start_byte(), else_br.end_byte(), format!("({src})")));
    }
    edits
}

fn whole_span_edit(
    source: &SourceFile,
    node: Node<'_>,
    condition: Node<'_>,
    if_br: Node<'_>,
    else_br: Node<'_>,
) -> Edit {
    let span = (node.start_byte(), node.end_byte());
    let replacement = if node.child_by_field_name("alternative").is_none() {
        super::branches::src_of(source, if_br)
    } else {
        make_ternary_form(source, node, condition, if_br, else_br)
    };
    (span.0, span.1, replacement)
}

pub(crate) fn is_arithmetic(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "binary" {
        return false;
    }
    let op = operator_text(source, node);
    matches!(op, "+" | "-" | "*" | "/" | "%" | "**")
}

fn operator_text(source: &SourceFile, node: Node<'_>) -> &'static str {
    match node.child_by_field_name("operator").map(|o| super::branches::text(source, o)) {
        Some(b"+") => "+",
        Some(b"-") => "-",
        Some(b"*") => "*",
        Some(b"/") => "/",
        Some(b"%") => "%",
        Some(b"**") => "**",
        _ => "",
    }
}

pub(crate) fn require_parentheses(node: Node<'_>) -> bool {
    match node.kind() {
        "if_modifier" | "unless_modifier" | "while_modifier" | "until_modifier"
        | "rescue_modifier" | "irange" | "erange" => true,
        "binary" => logical_operator(node),
        _ => false,
    }
}

fn logical_operator(node: Node<'_>) -> bool {
    node.child_by_field_name("operator")
        .map(|op| matches!(op.kind(), "and" | "or"))
        .unwrap_or(false)
}

pub(crate) fn require_braces(node: Node<'_>) -> bool {
    if node.kind() != "hash" {
        return false;
    }
    let mut cur = node.walk();
    !node
        .children(&mut cur)
        .any(|c| !c.is_named() && c.kind() == "{")
}

pub(crate) fn wrap_arg(source: &SourceFile, arg: Node<'_>) -> String {
    let src = super::branches::src_of(source, arg);
    if require_parentheses(arg) {
        format!("({src})")
    } else if require_braces(arg) {
        format!("{{ {src} }}")
    } else {
        src
    }
}

pub(crate) fn pair_branches<'a>(
    source: &SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    let (_, if_br, Some(else_br)) = branches(source, node)? else {
        return None;
    };
    Some((if_br, else_br))
}

pub(crate) fn dotted_call(node: Option<Node<'_>>) -> bool {
    let Some(node) = node else {
        return false;
    };
    if node.kind() != "call" {
        return false;
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| !c.is_named() && c.kind() == ".")
}
