//! Block-form inversion for Style/InverseMethods (`select { !x.y? }` …).

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, for_each_descendant, method_node, named_kids};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

use super::tables;

pub(super) struct BlockHit {
    pub start: usize,
    pub end: usize,
    pub msg: String,
    pub edits: Vec<(usize, usize, String)>,
    /// Span of the negated inner expression (`!f.even?`, `f != 7`, …).
    pub inner: (usize, usize),
}

/// Sole statement of a node (block body / parenthesized group), comments skipped.
pub(super) fn sole_statement<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let stmts: Vec<_> = named_kids(node)
        .into_iter()
        .filter(|c| c.kind() != "comment")
        .collect();
    match stmts.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

pub(super) fn block_hit<'a>(
    source: &SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<(usize, usize, String, Vec<(usize, usize, String)>)> {
    let hit = block_hit_inner(source, node, config)?;
    Some((hit.start, hit.end, hit.msg, hit.edits))
}

fn block_hit_inner<'a>(
    source: &SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<BlockHit> {
    let parent = block_parent(node)?;
    let method = call_method_name(source, parent)?;
    let inverse = tables::lookup_block(config, method)?.to_string();
    if double_negated(parent) || has_next(node) {
        return None;
    }
    let body = sole_statement(node.child_by_field_name("body")?)?;
    let inner = inner_negation(source, body)?;
    finish_hit(parent, method, &inverse, inner)
}

/// Block owned by a filtering call (block node is a field of its call).
fn block_parent<'a>(node: Node<'a>) -> Option<Node<'a>> {
    if !matches!(node.kind(), "block" | "do_block") {
        return None;
    }
    let parent = node.parent()?;
    matches!(parent.kind(), "call" | "command" | "command_call").then_some(parent)
}

/// Assemble the hit: selector replacement plus inner-negation edits.
fn finish_hit(
    parent: Node<'_>,
    method: &[u8],
    inverse: &str,
    inner: InnerNegation,
) -> Option<BlockHit> {
    let method_str = String::from_utf8_lossy(method).into_owned();
    let sel = method_node(parent)?;
    let mut edits = vec![(sel.start_byte(), sel.end_byte(), inverse.to_string())];
    edits.extend(inner.edits);
    Some(BlockHit {
        start: parent.start_byte(),
        end: parent.end_byte(),
        msg: tables::msg(inverse, &method_str),
        edits,
        inner: inner.span,
    })
}

/// `!!(foo.select { … })` — the whole call is already double-inverted.
fn double_negated(call: Node<'_>) -> bool {
    let parent = call.parent();
    let grand = parent.and_then(|p| p.parent());
    let bang = |n: Option<Node<'_>>| n.is_some_and(super::is_bang_unary);
    bang(parent) && bang(grand)
}

fn has_next(node: Node<'_>) -> bool {
    let mut found = false;
    for_each_descendant(node, |n| {
        if n.kind() == "next" {
            found = true;
        }
    });
    found
}

struct InnerNegation {
    span: (usize, usize),
    edits: Vec<(usize, usize, String)>,
}

/// The negated expression inside the block body: `!x.y?`, `x != 7`, `x !~ /re/`,
/// optionally wrapped in parentheses.
fn inner_negation<'a>(source: &SourceFile, body: Node<'a>) -> Option<InnerNegation> {
    match body.kind() {
        "unary" => {
            let op = bang_token(body)?;
            Some(InnerNegation {
                span: (body.start_byte(), body.end_byte()),
                edits: vec![(op.start_byte(), op.end_byte(), String::new())],
            })
        }
        "binary" => equality_negation(source, body),
        "parenthesized_statements" => {
            let inner = sole_statement(body)?;
            let hit = inner_negation(source, inner)?;
            let mut edits = vec![
                (body.start_byte(), inner.start_byte(), String::new()),
                (inner.end_byte(), body.end_byte(), String::new()),
            ];
            edits.extend(hit.edits);
            Some(InnerNegation {
                span: hit.span,
                edits,
            })
        }
        _ => None,
    }
}

fn bang_token(body: Node<'_>) -> Option<Node<'_>> {
    body.children(&mut body.walk())
        .find(|c| !c.is_named() && (c.kind() == "!" || c.kind() == "not"))
}

fn equality_negation(source: &SourceFile, body: Node<'_>) -> Option<InnerNegation> {
    let op = body.child_by_field_name("operator")?;
    let bytes = &source.as_bytes()[op.start_byte()..op.end_byte()];
    let replacement = match bytes {
        b"!=" => "==",
        b"!~" => "=~",
        _ => return None,
    };
    Some(InnerNegation {
        span: (body.start_byte(), body.end_byte()),
        edits: vec![(
            op.start_byte(),
            op.end_byte(),
            replacement.to_string(),
        )],
    })
}

/// Offenses inside a flagged inverse block are covered by it (RuboCop
/// `ignore_node`); the inner `!` unary must not be reported separately.
pub(super) fn covers_unary(source: &SourceFile, unary: Node<'_>, config: &CopConfig) -> bool {
    let mut cur = unary.parent();
    while let Some(node) = cur {
        if matches!(node.kind(), "block" | "do_block") {
            return block_hit_inner(source, node, config)
                .is_some_and(|h| h.inner == (unary.start_byte(), unary.end_byte()));
        }
        cur = node.parent();
    }
    false
}
