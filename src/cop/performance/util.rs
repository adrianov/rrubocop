//! Shared helpers for Performance cops: offense reporting and call-node access.

use tree_sitter::Node;

use crate::cop::Cop;
use crate::cop::shared::{
    named_kids, node_bytes, push_replace,
};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

/// An offense over `start..end` with the edits that fix it (empty = not correctable).
pub struct Hit {
    pub start: usize,
    pub end: usize,
    pub msg: String,
    pub edits: Vec<(usize, usize, String)>,
}

impl Hit {
    pub fn new(start: usize, end: usize, msg: String) -> Self {
        Self {
            start,
            end,
            msg,
            edits: Vec::new(),
        }
    }

    pub fn node(node: Node<'_>, msg: String) -> Self {
        Self::new(node.start_byte(), node.end_byte(), msg)
    }

    pub fn edit(mut self, start: usize, end: usize, text: impl Into<String>) -> Self {
        self.edits.push((start, end, text.into()));
        self
    }
}

/// Record `hit` as a diagnostic and queue its edits for autocorrect.
pub fn emit(
    cop: &dyn Cop,
    source: &SourceFile,
    hit: Hit,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(hit.start);
    let mut diag = cop.diagnostic(source, line, col, hit.msg);
    diag.correctable = !hit.edits.is_empty();
    diag.highlight_length = highlight_len(source, hit.start, hit.end);
    for (start, end, text) in hit.edits {
        diag.corrected = push_replace(corrections, start, end, text, cop.name());
    }
    diagnostics.push(diag);
}

/// `emit` for an optional hit.
pub fn emit_opt(
    cop: &dyn Cop,
    source: &SourceFile,
    hit: Option<Hit>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if let Some(hit) = hit {
        emit(cop, source, hit, diagnostics, corrections);
    }
}

fn highlight_len(source: &SourceFile, start: usize, end: usize) -> usize {
    let bytes = &source.as_bytes()[start..end];
    String::from_utf8_lossy(bytes.split(|&b| b == b'\n').next().unwrap_or(bytes))
        .chars()
        .count()
}

/// Dot text of a call: `.` or `&.`.
pub fn dot<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a str {
    node.child_by_field_name("operator")
        .and_then(|op| std::str::from_utf8(node_bytes(source, op)).ok())
        .unwrap_or(".")
}

pub fn is_call(node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command")
}

/// Block (`{}` / `do end`) attached to a call.
pub fn block_of(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("block")
}

/// Sole non-comment statement of a block body.
pub fn sole_stmt(block: Node<'_>) -> Option<Node<'_>> {
    let body = block.child_by_field_name("body")?;
    let stmts: Vec<_> = named_kids(body)
        .into_iter()
        .filter(|c| c.kind() != "comment")
        .collect();
    match stmts.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

/// Index arguments of `recv[…]`, excluding the receiver, blocks, and comments.
pub fn index_args(node: Node<'_>) -> Vec<Node<'_>> {
    let object = node.child_by_field_name("object").map(|o| o.id());
    named_kids(node)
        .into_iter()
        .filter(|c| Some(c.id()) != object && !matches!(c.kind(), "block" | "do_block" | "comment"))
        .collect()
}

/// The call owns a block, or is the sole statement of a block body
/// (RuboCop's `node.parent.block_type?`).
pub fn in_block(node: Node<'_>) -> bool {
    if block_of(node).is_some() {
        return true;
    }
    node.parent()
        .filter(|p| matches!(p.kind(), "block_body" | "body_statement"))
        .is_some_and(|s| {
            named_kids(s).len() == 1 && s.parent().is_some_and(|b| b.kind().ends_with("block"))
        })
}

/// Operator text of a `binary` node.
pub fn binary_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let op = node.child_by_field_name("operator")?;
    Some(node_bytes(source, op))
}

/// Raw content bytes of a string literal with no interpolation.
fn plain_body(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        if !matches!(child.kind(), "string_content" | "escape_sequence") {
            return None;
        }
        body.extend_from_slice(node_bytes(source, child));
    }
    Some(body)
}

/// Value of a plain (non-interpolated) string literal.
pub fn plain_string(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if node.kind() != "string" {
        return None;
    }
    let body = String::from_utf8(plain_body(source, node)?).ok()?;
    if node_bytes(source, node).first() == Some(&b'\'') {
        return Some(body.replace("\\\\", "\\").replace("\\'", "'"));
    }
    Some(super::regex_meta::interpret_string_escapes(&body))
}
