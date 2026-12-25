//! Branch collection, body-text extraction and offense ranges for
//! Lint/DuplicateBranch, plus literal-branch classification.

use tree_sitter::Node;

use crate::parse::source::SourceFile;

/// Branch position: a `then`-style body or an `else` clause body.
#[derive(Clone, Copy)]
pub(super) enum Branch<'a> {
    Body(Node<'a>),
    Else(Node<'a>),
}

impl<'a> Branch<'a> {
    pub(super) fn node(self) -> Node<'a> {
        match self {
            Branch::Body(n) | Branch::Else(n) => n,
        }
    }
}

/// Body text: the clause content after its keyword token, whitespace-trimmed.
pub(super) fn body_text<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    let base = node.start_byte();
    let all = &source.as_bytes()[base..node.end_byte()];
    let rest = &all[keyword_end(node, base).min(all.len())..];
    let lead = rest
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(rest.len());
    trim_ws(&rest[lead..])
}

fn keyword_end(node: Node<'_>, base: usize) -> usize {
    // Only clause wrappers (`then`/`else`) carry a leading keyword token;
    // raw branch expressions (ternary operands, `!x`) must keep their text.
    if !matches!(node.kind(), "then" | "else") {
        return 0;
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .take_while(|c| !c.is_named())
        .map(|c| c.end_byte() - base)
        .last()
        .unwrap_or(0)
}

fn trim_ws(bytes: &[u8]) -> &[u8] {
    let trail = bytes
        .iter()
        .rposition(|b| !b.is_ascii_whitespace())
        .map_or(0, |i| i + 1);
    &bytes[..trail]
}

fn else_keyword_range(node: Node<'_>) -> (usize, usize) {
    node.children(&mut node.walk())
        .find(|c| !c.is_named() && c.kind() == "else")
        .map_or((node.start_byte(), node.end_byte()), |c| {
            (c.start_byte(), c.end_byte())
        })
}

/// Offense span: the `else` keyword for repeated else clauses, the whole
/// `when`/`rescue`/`in`/`elsif` clause for their bodies, and the branch node
/// itself for if/unless/ternary bodies.
pub(super) fn offense_range(branch: Branch<'_>) -> (usize, usize) {
    let node = branch.node();
    match branch {
        Branch::Else(_) => else_keyword_range(node),
        Branch::Body(_) => match node.parent().map(|p| p.kind()) {
            Some("when") | Some("rescue") | Some("in_clause") | Some("elsif") | None => {
                let p = node.parent().unwrap_or(node);
                (p.start_byte(), p.end_byte())
            }
            _ => (node.start_byte(), node.end_byte()),
        },
    }
}

const LITERAL_KINDS: &[&str] = &[
    "string",
    "integer",
    "float",
    "simple_symbol",
    "symbol",
    "delimited_symbol",
    "character",
    "true",
    "false",
    "nil",
    "array",
    "hash",
    "range",
    "regex",
];

fn has_interpolation(node: Node<'_>) -> bool {
    if node.kind() == "interpolation" {
        return true;
    }
    let mut cur = node.walk();
    node.children(&mut cur).any(has_interpolation)
}

fn is_basic_literal(node: Node<'_>) -> bool {
    match node.kind() {
        "integer" | "float" | "true" | "false" | "nil" | "string_content" => true,
        "string" | "simple_symbol" | "symbol" | "delimited_symbol" | "character" => {
            !has_interpolation(node)
        }
        _ => false,
    }
}

/// Unwraps `then`/`else` clause wrappers to the single body expression.
pub(super) fn unwrap_clause(node: Node<'_>) -> Node<'_> {
    if matches!(node.kind(), "then" | "else") {
        let mut cur = node.walk();
        let kids: Vec<_> = node.named_children(&mut cur).collect();
        if kids.len() == 1 {
            return kids[0];
        }
    }
    node
}

pub(super) fn is_const_branch(node: Node<'_>) -> bool {
    matches!(node.kind(), "constant" | "scope_resolution")
}

fn all_basic(node: Node<'_>, ignore_const: bool) -> bool {
    if node.kind() == "pair" || is_basic_literal(node) {
        return true;
    }
    if ignore_const && is_const_branch(node) {
        return true;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .all(|c| all_basic(c, ignore_const))
}

/// Composite literal: every descendant must be a basic literal (or a hash
/// pair / constant when ignoring constants).
pub(super) fn literal_branch(node: Node<'_>, ignore_const: bool) -> bool {
    if !LITERAL_KINDS.contains(&node.kind()) {
        return false;
    }
    if is_basic_literal(node) {
        return true;
    }
    all_basic(node, ignore_const)
}
