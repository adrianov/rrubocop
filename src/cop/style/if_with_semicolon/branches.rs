//! Branch / message helpers for Style/IfWithSemicolon.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::parse::source::SourceFile;

const MSG_IF_ELSE: &str = "Do not use `{} {};` - use `if/else` instead.";
const MSG_NEWLINE: &str = "Do not use `{} {};` - use a newline instead.";
const MSG_TERNARY: &str = "Do not use `{} {};` - use a ternary operator instead.";

pub(super) fn keyword(node: Node<'_>) -> &'static str {
    if node.kind() == "unless" {
        "unless"
    } else {
        "if"
    }
}

pub(super) fn message(node: Node<'_>, kw: &str, cond: &str) -> String {
    let template = if require_newline(node) {
        MSG_NEWLINE
    } else if else_is_if_or_begin(node) || has_masgn_or_block(node) {
        MSG_IF_ELSE
    } else {
        MSG_TERNARY
    };
    template.replacen("{}", kw, 1).replacen("{}", cond, 1)
}

pub(super) fn semicolon_offset(source: &SourceFile, node: Node<'_>) -> Option<usize> {
    let mut cur = node.walk();
    let then_n = node.children(&mut cur).find(|ch| ch.kind() == "then")?;
    node_bytes(source, then_n)
        .starts_with(b";")
        .then_some(then_n.start_byte())
}

pub(super) fn condition_text(source: &SourceFile, node: Node<'_>) -> String {
    let mut cur = node.walk();
    let mut after_kw = false;
    for child in node.children(&mut cur) {
        if !after_kw {
            if matches!(child.kind(), "if" | "unless") && !child.is_named() {
                after_kw = true;
            }
            continue;
        }
        if child.kind() == "then" {
            break;
        }
        if child.is_named() {
            return node_text(source, child);
        }
    }
    String::new()
}

pub(super) fn require_newline(node: Node<'_>) -> bool {
    branch_nodes(node)
        .iter()
        .any(|b| is_begin_like(*b) || return_with_args(*b))
}

pub(super) fn else_is_if_or_begin(node: Node<'_>) -> bool {
    else_branch(node).is_some_and(|e| matches!(e.kind(), "if" | "unless") || is_begin_like(e))
}

pub(super) fn has_masgn_or_block(node: Node<'_>) -> bool {
    branch_nodes(node).iter().any(|b| {
        matches!(b.kind(), "block" | "do_block")
            || (matches!(b.kind(), "assignment" | "operator_assignment") && has_masgn(*b))
    })
}

fn has_masgn(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .any(|c| matches!(c.kind(), "left_assignment_list" | "destructured_left_assignment"))
}

fn is_begin_like(node: Node<'_>) -> bool {
    if node.kind() == "begin" {
        return true;
    }
    if !matches!(node.kind(), "then" | "else") {
        return false;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| !matches!(c.kind(), "else" | "then"))
        .count()
        >= 2
}

fn return_with_args(node: Node<'_>) -> bool {
    if node.kind() != "return" {
        return false;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur).next().is_some()
}

fn branch_nodes(node: Node<'_>) -> Vec<Node<'_>> {
    let mut out = Vec::new();
    if let Some(t) = then_body(node) {
        out.push(t);
    }
    if let Some(e) = else_branch(node) {
        out.push(e);
    }
    out
}

pub(super) fn then_body(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    let then_n = node.children(&mut cur).find(|c| c.kind() == "then")?;
    let mut tcur = then_n.walk();
    then_n
        .named_children(&mut tcur)
        .find(|c| c.kind() != "comment")
        .or(Some(then_n))
}

pub(super) fn else_branch(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    let else_n = node.children(&mut cur).find(|c| c.kind() == "else")?;
    let mut ecur = else_n.walk();
    else_n
        .named_children(&mut ecur)
        .find(|c| c.kind() != "else")
}
