//! Conditional block-body shapes for Style/MapCompactWithConditionalBlock.

use tree_sitter::Node;

use super::branch::{branches, Branches};
use super::nexts::{is_arg, is_next_of, missing_or_bare_next, skipped};
use crate::cop::shared::{named_kids, node_text};
use crate::parse::source::SourceFile;

pub struct ConditionalBody<'a> {
    pub arg: Node<'a>,
    pub cond_text: String,
    pub value_truthy: bool,
}

/// The single parameter identifier of the block, if there is exactly one.
fn block_argument<'a>(block: Node<'a>) -> Option<Node<'a>> {
    let params = block.child_by_field_name("parameters")?;
    let args: Vec<_> = named_kids(params)
        .into_iter()
        .filter(|c| c.kind() == "identifier")
        .collect();
    match args.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

/// Statements of the block body (comments skipped); bodies are wrapped in
/// `block_body`.
fn body_statements<'a>(block: Node<'a>) -> Option<Vec<Node<'a>>> {
    let body = block.child_by_field_name("body")?;
    Some(named_kids(body)
        .into_iter()
        .filter(|c| c.kind() != "comment")
        .collect())
}

/// If/ternary shapes (reference alternatives 1–4):
/// 1. `cond ? e : (next | absent)`          → select
/// 2. `cond ? (next | absent) : e`          → reject
/// 3. `cond ? (next e) : (next | nil | absent)` → select
/// 4. `cond ? (next | nil | absent) : (next e)` → reject
fn match_branches(source: &SourceFile, b: &Branches<'_>, arg: Node<'_>) -> Option<bool> {
    let (t, f) = (b.truthy, b.falsy);
    // 1/2: bare argument against an absent or valueless-`next` counterpart.
    if is_arg(source, t, arg) && missing_or_bare_next(f) {
        return Some(true);
    }
    // 3/4: `next e` against an absent, valueless-`next`, or nil counterpart.
    if is_next_of(source, t, arg) && skipped(f) {
        return Some(true);
    }
    if missing_or_bare_next(t) && is_arg(source, f, arg) {
        return Some(false);
    }
    if skipped(t) && is_next_of(source, f, arg) {
        return Some(false);
    }
    None
}


/// Guard-clause pairs (reference alternatives 5–6): `next [e] if|unless cond`
/// followed by the argument or by `nil`.
fn match_guard_pair<'a>(
    source: &SourceFile,
    first: Node<'a>,
    last: Node<'_>,
    arg: Node<'a>,
) -> Option<(bool, Node<'a>)> {
    let b = branches(first)?;
    let has_value = guard_has_value(source, b.truthy, b.falsy, arg)?;
    // Reference `truthy_branch_for_guard?`: if-form keeps the value when the
    // guarded branch has one; unless-form mirrors the written branch.
    let value_truthy = if b.is_if_form {
        has_value
    } else {
        !has_value
    };
    guard_outcome(source, has_value, last, arg, value_truthy, b.cond)
}

/// Exactly one guarded branch, holding `next arg`?
fn guard_has_value(
    source: &SourceFile,
    truthy: Option<Node<'_>>,
    falsy: Option<Node<'_>>,
    arg: Node<'_>,
) -> Option<bool> {
    match (truthy, falsy) {
        (Some(n), None) | (None, Some(n)) => Some(is_next_of(source, Some(n), arg)),
        _ => None,
    }
}

/// The pair ends on the argument (no value) or on nil (with value).
fn guard_outcome<'a>(
    source: &SourceFile,
    has_value: bool,
    last: Node<'_>,
    arg: Node<'a>,
    value_truthy: bool,
    cond: Node<'a>,
) -> Option<(bool, Node<'a>)> {
    if (is_arg(source, Some(last), arg) && !has_value) || (last.kind() == "nil" && has_value) {
        return Some((value_truthy, cond));
    }
    None
}

/// Match a block whose body is a conditional over its single argument.
pub fn match_block<'a>(source: &SourceFile, node: Node<'a>) -> Option<ConditionalBody<'a>> {
    // Accept either the call with a block or the block node itself.
    let block = match node.kind() {
        "block" | "do_block" => node,
        _ => node
            .children(&mut node.walk())
            .find(|c| matches!(c.kind(), "block" | "do_block"))?,
    };
    let arg = block_argument(block)?;
    let stmts = body_statements(block)?;
    let (value_truthy, cond) = match_stmt(source, &stmts, arg)?;
    Some(ConditionalBody {
        arg,
        cond_text: node_text(source, cond),
        value_truthy,
    })
}

fn match_stmt<'a>(
    source: &SourceFile,
    stmts: &[Node<'a>],
    arg: Node<'a>,
) -> Option<(bool, Node<'a>)> {
    match stmts {
        [only] => {
            let b = branches(*only)?;
            match_branches(source, &b, arg).map(|t| (t, b.cond))
        }
        [first, last] => match_guard_pair(source, *first, *last, arg).map(|(t, _)| (t, *first)),
        _ => None,
    }
}
