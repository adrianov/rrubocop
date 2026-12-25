//! Conditional-branch normalization and `next`-value classification for
//! Style/MapCompactWithConditionalBlock.

use tree_sitter::Node;

use crate::cop::shared::{named_kids, node_bytes};
use crate::parse::source::SourceFile;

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
        "if" => stmt
            .child_by_field_name("alternative")
            .and_then(unwrap_branch),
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
            stmt.child_by_field_name("alternative")
                .and_then(unwrap_branch),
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

/// A bare `next` with no value.
pub(super) fn is_bare_next(node: Option<Node<'_>>) -> bool {
    node.is_some_and(|n| n.kind() == "next" && named_kids(n).is_empty())
}

/// The value carried by a `next` statement (`next e` may parse as `command`).
fn next_value<'a>(source: &SourceFile, n: Node<'a>) -> Option<Node<'a>> {
    if n.kind() == "next" {
        return plain_next_value(n);
    }
    let m = crate::cop::shared::call_method_name(source, n)?;
    if m == b"next" && matches!(n.kind(), "call" | "command" | "command_call") {
        return command_next_value(n);
    }
    None
}

/// `next e` as a plain statement; `next (e)` wraps the value.
fn plain_next_value<'a>(n: Node<'a>) -> Option<Node<'a>> {
    let kids = named_kids(n);
    let [value] = kids.as_slice() else {
        return None;
    };
    if value.kind() == "argument_list" {
        single_argument(*value)
    } else {
        Some(*value)
    }
}

/// The lone argument of a command-form `next` call.
fn command_next_value<'a>(n: Node<'a>) -> Option<Node<'a>> {
    match crate::cop::shared::argument_nodes(n).as_slice() {
        [value] => Some(*value),
        _ => None,
    }
}

/// The single named child, if exactly one.
fn single_argument<'a>(n: Node<'a>) -> Option<Node<'a>> {
    let kids = named_kids(n);
    match kids.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

/// `next e` where `e` is the block argument.
pub(super) fn is_next_of(source: &SourceFile, node: Option<Node<'_>>, arg: Node<'_>) -> bool {
    node.is_some_and(|n| {
        next_value(source, n).is_some_and(|value| {
            value.kind() == "identifier" && node_bytes(source, value) == node_bytes(source, arg)
        })
    })
}

pub(super) fn is_nil(node: Option<Node<'_>>) -> bool {
    node.is_some_and(|n| n.kind() == "nil")
}

pub(super) fn is_arg(source: &SourceFile, node: Option<Node<'_>>, arg: Node<'_>) -> bool {
    node.is_some_and(|n| {
        n.kind() == "identifier" && node_bytes(source, n) == node_bytes(source, arg)
    })
}

/// Absent or a valueless `next`.
pub(super) fn missing_or_bare_next(node: Option<Node<'_>>) -> bool {
    node.is_none() || is_bare_next(node)
}

/// Absent, a valueless `next`, or nil.
pub(super) fn skipped(node: Option<Node<'_>>) -> bool {
    missing_or_bare_next(node) || is_nil(node)
}
