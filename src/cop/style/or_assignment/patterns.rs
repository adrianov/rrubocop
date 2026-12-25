//! Pattern matchers for OrAssignment: ternary/if and unless assignment shapes.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

mod lvar;

use lvar::{enclosing_scope, lvar_assigned_before};

pub(super) fn var_kind(kind: &str) -> bool {
    matches!(
        kind,
        "identifier" | "instance_variable" | "class_variable" | "global_variable"
    )
}

pub(super) fn var_name<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    node_bytes(source, node)
}

/// Sole statement of a wrapper node (`then` / `else` bodies).
fn sole_stmt(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    let stmts: Vec<_> = node
        .named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .collect();
    match stmts.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

fn has_direct_else(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur).any(|c| c.kind() == "else")
}

fn conditional_parts<'a>(right: Node<'a>) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    Some((
        right.child_by_field_name("condition")?,
        right.child_by_field_name("consequence")?,
        right.child_by_field_name("alternative")?,
    ))
}

/// `if cond then x else y end` form: (condition, then-stmt, else-stmt).
fn if_form_parts<'a>(right: Node<'a>) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    let condition = right.child_by_field_name("condition")?;
    let consequence = right.child_by_field_name("consequence")?;
    let then = sole_stmt(consequence)?;
    let alternative = else_body_stmt(right)?;
    Some((condition, then, alternative))
}

/// Both condition and consequence reference the same variable as `left`.
fn self_reference(
    source: &SourceFile,
    left: Node<'_>,
    condition: Node<'_>,
    consequence: Node<'_>,
) -> bool {
    let name = var_name(source, left);
    var_kind(condition.kind())
        && var_kind(consequence.kind())
        && var_name(source, condition) == name
        && var_name(source, consequence) == name
}

/// `x = x ? x : y` / `x = if x then x else y end` — the captured default.
pub(super) fn ternary_assignment<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    let left = node.child_by_field_name("left")?;
    if !var_kind(left.kind()) {
        return None;
    }
    let right = node.child_by_field_name("right")?;
    let (condition, consequence, alternative) = match right.kind() {
        "conditional" => conditional_parts(right)?,
        "if" => if_form_parts(right)?,
        _ => return None,
    };
    // An if/elsif alternative is not a plain default — RuboCop skips it.
    if matches!(alternative.kind(), "conditional" | "if" | "elsif") {
        return None;
    }
    self_reference(source, left, condition, consequence).then_some((left, alternative))
}

fn else_body_stmt(node: Node<'_>) -> Option<Node<'_>> {
    let else_node = node.child_by_field_name("alternative").or_else(|| {
        let mut cur = node.walk();
        node.named_children(&mut cur).find(|c| c.kind() == "else")
    })?;
    if else_node.kind() == "else" {
        sole_stmt(else_node)
    } else {
        Some(else_node)
    }
}

/// `(sole body stmt, condition)` for prefix/postfix unless; `None` with an else.
fn unless_body_condition<'a>(node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    match node.kind() {
        "unless" => {
            if has_direct_else(node) {
                return None;
            }
            let then = node.child_by_field_name("consequence")?;
            Some((sole_stmt(then)?, node.child_by_field_name("condition")?))
        }
        "unless_modifier" => Some((
            node.child_by_field_name("body")?,
            node.child_by_field_name("condition")?,
        )),
        _ => None,
    }
}

fn condition_matches_left(source: &SourceFile, left: Node<'_>, condition: Node<'_>) -> bool {
    var_kind(left.kind())
        && var_kind(condition.kind())
        && var_name(source, condition) == var_name(source, left)
}

/// lvar conditions parse as method calls unless previously assigned.
fn lvar_condition_unassigned(source: &SourceFile, condition: Node<'_>, name: &[u8]) -> bool {
    condition.kind() == "identifier"
        && !lvar_assigned_before(
            source,
            enclosing_scope(condition),
            condition.start_byte(),
            name,
        )
}

/// `unless x; x = y; end` (prefix) / `x = y unless x` (postfix) —
/// returns the assigned variable and the default value.
pub(super) fn unless_assignment<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    let (body, condition) = unless_body_condition(node)?;
    if body.kind() != "assignment" {
        return None;
    }
    let left = body.child_by_field_name("left")?;
    if !condition_matches_left(source, left, condition) {
        return None;
    }
    let name = var_name(source, left);
    if lvar_condition_unassigned(source, condition, name) {
        return None;
    }
    let value = body.child_by_field_name("right")?;
    Some((left, value))
}
