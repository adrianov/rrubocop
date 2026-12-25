//! Rescue-shape detection for Lint/SuppressedExceptionInNumberConversion:
//! which rescue clauses guard a numeric constructor call with a bare `nil`
//! handler.

use tree_sitter::Node;

use report::{offense_span, prefer_text};
use super::{SuppressedExceptionInNumberConversion, push};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_text,
};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

const CONSTRUCTORS: [&str; 5] = ["Integer", "BigDecimal", "Complex", "Rational", "Float"];
const EXPECTED_EXCEPTION_CLASSES: [&str; 4] = [
    "ArgumentError",
    "TypeError",
    "::ArgumentError",
    "::TypeError",
];

/// `Integer(arg)` / `Kernel.Integer(arg)` / `::Kernel.Float(arg)` —
/// single-arg Float, 1..=2 args for the rest.
fn numeric_constructor(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "call" {
        return false;
    }
    let name = String::from_utf8_lossy(call_method_name(source, node).unwrap_or(b"")).into_owned();
    if !CONSTRUCTORS.contains(&name.as_str()) {
        return false;
    }
    if let Some(recv) = call_receiver(node) {
        if !is_const_named(source, recv, b"Kernel") {
            return false;
        }
    }
    let argc = argument_nodes(node).len();
    if name == "Float" {
        argc == 1
    } else {
        (1..=2).contains(&argc)
    }
}

/// Unwraps a lone `body_statement` (do-block bodies).
fn sole_statement(node: Node<'_>) -> Option<Node<'_>> {
    if node.kind() != "body_statement" {
        return Some(node);
    }
    let mut cur = node.walk();
    let kids: Vec<Node<'_>> = node.named_children(&mut cur).collect();
    if kids.len() == 1 { Some(kids[0]) } else { None }
}

/// The rescue clause accepts no exception list beyond ArgumentError/TypeError,
/// no `=> e` filter, and a nil-or-empty body.
fn nil_rescue_clause(source: &SourceFile, rescue_node: Node<'_>) -> bool {
    if rescue_node
        .child_by_field_name("exception_variable")
        .is_some()
    {
        return false;
    }
    if !rescue_exceptions_ok(source, rescue_node) {
        return false;
    }
    match rescue_node.child_by_field_name("body") {
        None => true,
        Some(then) => sole_nil_body(then),
    }
}

/// matches `rescue ArgumentError` — multiple classes never match
fn rescue_exceptions_ok(source: &SourceFile, rescue_node: Node<'_>) -> bool {
    let Some(exceptions) = rescue_node.child_by_field_name("exceptions") else {
        return true;
    };
    let mut cur = exceptions.walk();
    let listed: Vec<Node<'_>> = exceptions.named_children(&mut cur).collect();
    listed.len() <= 1
        && listed
            .iter()
            .all(|c| EXPECTED_EXCEPTION_CLASSES.contains(&node_text(source, *c).as_str()))
}

fn sole_nil_body(then: Node<'_>) -> bool {
    let mut cur = then.walk();
    let kids: Vec<Node<'_>> = then.named_children(&mut cur).collect();
    kids.len() == 1 && kids[0].kind() == "nil"
}

/// Statements of `parent` preceding the rescue clause.
fn guarded_body<'a>(parent: Node<'a>, rescue_node: Node<'_>) -> Option<Node<'a>> {
    let mut cur = parent.walk();
    let before: Vec<Node<'_>> = parent
        .named_children(&mut cur)
        .take_while(|c| c.id() != rescue_node.id())
        .filter(|c| !matches!(c.kind(), "block_parameters" | "lambda_parameters"))
        .collect();
    before.into_iter().next_back()
}

fn has_else_clause(parent: Node<'_>, rescue_node: Node<'_>) -> bool {
    let mut cur = parent.walk();
    parent
        .named_children(&mut cur)
        .skip_while(|c| c.id() != rescue_node.id())
        .any(|c| c.kind() == "else")
}

mod report;

/// `Integer(arg) rescue nil` — handler must be a bare `nil` literal.
pub(super) fn check_modifier(
    cop: &SuppressedExceptionInNumberConversion,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let Some(body) = node.child_by_field_name("body") else {
        return;
    };
    if !numeric_constructor(source, body) {
        return;
    }
    if !node
        .child_by_field_name("handler")
        .is_some_and(|h| h.kind() == "nil")
    {
        return;
    }
    let prefer_text = prefer_text(source, body);
    push(
        cop,
        source,
        node.start_byte(),
        node.end_byte(),
        prefer_text,
        diagnostics,
        corrections,
    );
}

/// `begin ... rescue ... end` (and do-block rescue): the guarded body is the
/// statements preceding the `rescue` keyword.
pub(super) fn check_rescue(
    cop: &SuppressedExceptionInNumberConversion,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let Some(parent) = node.parent() else {
        return;
    };
    let Some(body) = guarded_body(parent, node).and_then(sole_statement) else {
        return;
    };
    if !numeric_constructor(source, body) || !nil_rescue_clause(source, node) {
        return;
    }
    if has_else_clause(parent, node) {
        return;
    }
    let prefer_text = prefer_text(source, body);
    let (start, end) = offense_span(parent, body, node);
    push(
        cop,
        source,
        start,
        end,
        prefer_text,
        diagnostics,
        corrections,
    );
}

