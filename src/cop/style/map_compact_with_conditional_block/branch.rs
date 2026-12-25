//! Conditional-branch normalization for Style/MapCompactWithConditionalBlock.

use tree_sitter::Node;

use crate::cop::shared::named_kids;

/// One statement normalized to (condition, truthy stmt, falsy stmt) with
/// `unless` branches placed semantically (truthy = its `else`).
pub(super) struct Branches<'a> {
    pub cond: Node<'a>,
    pub truthy: Option<Node<'a>>,
    pub falsy: Option<Node<'a>>,
    pub is_if_form: bool,
}

pub(super) fn branches<'a>(stmt: Node<'a>) -> Option<Branches<'a>> {
    let cond = stmt.child_by_field_name("condition")?;
    match stmt.kind() {
        "conditional" | "if" | "if_modifier" => if_form(stmt, cond),
        "unless" | "unless_modifier" => unless_form(stmt, cond),
        _ => None,
    }
}

/// `cond ? a : b`, `if ... then ... else ... end`, `stmt if cond`.
fn if_form<'a>(stmt: Node<'a>, cond: Node<'a>) -> Option<Branches<'a>> {
    let truthy = match stmt.kind() {
        "if" => unwrap_branch(stmt.child_by_field_name("consequence")?),
        "if_modifier" => stmt.child_by_field_name("body"),
        _ => stmt.child_by_field_name("consequence"),
    };
    let falsy = match stmt.kind() {
        "if" => stmt.child_by_field_name("alternative").and_then(unwrap_branch),
        _ => stmt.child_by_field_name("alternative"),
    };
    Some(Branches {
        cond,
        truthy,
        falsy,
        is_if_form: true,
    })
}

/// `unless ... else ... end`, `stmt unless cond` (branches mirrored).
fn unless_form<'a>(stmt: Node<'a>, cond: Node<'a>) -> Option<Branches<'a>> {
    let (truthy, falsy) = match stmt.kind() {
        "unless" => (
            stmt.child_by_field_name("alternative").and_then(unwrap_branch),
            unwrap_branch(stmt.child_by_field_name("consequence")?),
        ),
        _ => (None, stmt.child_by_field_name("body")),
    };
    Some(Branches {
        cond,
        truthy,
        falsy,
        is_if_form: false,
    })
}

/// `then`/`else` wrappers hold the branch statements; unwrap a lone statement.
fn unwrap_branch<'a>(branch: Node<'a>) -> Option<Node<'a>> {
    if !matches!(branch.kind(), "then" | "else") {
        return Some(branch);
    }
    let stmts = named_kids(branch);
    match stmts.as_slice() {
        [only] if only.kind() != "comment" => Some(*only),
        _ => Some(branch),
    }
}
