//! Condition-chainability analysis for SoleNestedConditional.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

pub(super) enum Wrap {
    Parenthesized,
    MethodArguments,
}

fn unary_wrapping(source: &SourceFile, condition: Node<'_>) -> Option<Wrap> {
    let op = condition.child_by_field_name("operator")?;
    (node_bytes(source, op) == b"!").then_some(Wrap::Parenthesized)
}

fn binary_wrapping(source: &SourceFile, condition: Node<'_>) -> Option<Wrap> {
    let op = condition.child_by_field_name("operator")?;
    (node_bytes(source, op) == b"||").then_some(Wrap::Parenthesized)
}

fn call_wrapping(source: &SourceFile, condition: Node<'_>) -> Option<Wrap> {
    let args = condition.child_by_field_name("arguments")?;
    if args.named_child_count() == 0 || source.as_bytes()[args.start_byte()] != b'(' {
        return None;
    }
    Some(Wrap::MethodArguments)
}

/// `add_parentheses?` — wrap when the condition cannot ride bare in `&&`.
pub(super) fn needs_wrapping(source: &SourceFile, condition: Node<'_>) -> Option<Wrap> {
    match condition.kind() {
        "assignment" | "operator_assignment" => Some(Wrap::Parenthesized),
        "unary" => unary_wrapping(source, condition),
        "binary" => binary_wrapping(source, condition),
        "call" | "command" | "command_call" => call_wrapping(source, condition),
        _ => None,
    }
}

/// Negate `unless`: `&&` chains get parens, everything else a bare `!`.
fn negated_chainable(source: &SourceFile, condition: Node<'_>, wrapped: String) -> String {
    let and_chain = condition.kind() == "binary"
        && condition
            .child_by_field_name("operator")
            .is_some_and(|o| node_bytes(source, o) == b"&&");
    if and_chain {
        format!("!({wrapped})")
    } else {
        format!("!{wrapped}")
    }
}

/// `chainable_condition` — text usable inside the merged `&&` expression.
pub(super) fn chainable_condition(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let condition = condition_of(node)?;
    let unless_ = matches!(node.kind(), "unless" | "unless_modifier");
    let src = node_bytes(source, condition).to_vec();
    let wrapped = match needs_wrapping(source, condition) {
        Some(Wrap::Parenthesized) => Some(format!("({})", String::from_utf8_lossy(&src))),
        Some(Wrap::MethodArguments) => parenthesized_method_arguments(source, condition),
        None => None,
    }
    .unwrap_or_else(|| String::from_utf8_lossy(&src).into_owned());
    if !unless_ {
        return Some(wrapped);
    }
    Some(negated_chainable(source, condition, wrapped))
}

/// `x.to_a y` → `x.to_a(y)` — wrap unparenthesized call arguments.
fn parenthesized_method_arguments(source: &SourceFile, call: Node<'_>) -> Option<String> {
    let selector = call.child_by_field_name("method")?;
    let args = call.child_by_field_name("arguments")?;
    let bytes = source.as_bytes();
    let head = String::from_utf8_lossy(&bytes[call.start_byte()..selector.end_byte()]).into_owned();
    let args_src = String::from_utf8_lossy(&bytes[args.start_byte()..args.end_byte()]).into_owned();
    Some(format!("{head}({args_src})"))
}

/// Start of the branch's `if`/`unless` keyword (modifiers carry it inside).
pub(super) fn branch_keyword_start(source: &SourceFile, branch: Node<'_>) -> Option<usize> {
    let mut cur = branch.walk();
    branch
        .children(&mut cur)
        .find(|c| {
            !c.is_named()
                && (node_bytes(source, *c) == b"if" || node_bytes(source, *c) == b"unless")
        })
        .map(|c| c.start_byte())
}

pub(super) fn keyword_len(source: &SourceFile, node: Node<'_>) -> usize {
    match node.kind() {
        "unless" | "unless_modifier" => b"unless".len(),
        _ => {
            let _ = source;
            b"if".len()
        }
    }
}

pub(super) fn keyword(source: &SourceFile, node: Node<'_>) -> &'static str {
    match node.kind() {
        "unless" | "unless_modifier" => "unless",
        _ => {
            let _ = source;
            "if"
        }
    }
}

fn condition_of<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("condition")
}
