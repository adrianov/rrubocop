//! Style/NilLambda — lambdas/procs that always return nil → empty bodies.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, is_const_named, named_kids};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct NilLambda;

/// Sole non-comment statement of a block body.
fn sole_body(block: Node<'_>) -> Option<Node<'_>> {
    let body = block.child_by_field_name("body")?;
    // `do_block` bodies point straight at the statement; `{}` bodies nest one level.
    let mut stmts: Vec<_> = if matches!(body.kind(), "nil" | "return" | "next" | "break") {
        vec![body]
    } else {
        named_kids(body)
            .into_iter()
            .filter(|c| c.kind() != "comment")
            .collect()
    };
    if stmts.len() != 1 {
        return None;
    }
    let only = stmts.pop()?;
    // The body of `-> { nil }` nests the statement one more level.
    match only.kind() {
        "nil" | "return" | "next" | "break" => Some(only),
        _ => None,
    }
}

fn is_nil_literal(node: Node<'_>) -> bool {
    node.kind() == "nil"
}

/// `{return next break} nil` shape: control keyword with exactly a nil argument.
fn keyword_returns_nil(node: Node<'_>) -> bool {
    if !matches!(node.kind(), "return" | "next" | "break") {
        return false;
    }
    let args: Vec<Node<'_>> = match node.child_by_field_name("arguments") {
        Some(a) => named_kids(a),
        None => {
            let mut cur = node.walk();
            node.named_children(&mut cur)
                .find(|c| c.kind() == "argument_list")
                .map(named_kids)
                .unwrap_or_default()
        }
    };
    args.len() == 1 && is_nil_literal(args[0])
}

fn is_lambda_form(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() == "lambda" {
        return true;
    }
    if let Some(parent) = node.parent() {
        if matches!(call_method_name(source, parent), Some(b"lambda")) {
            return call_receiver(parent).is_none();
        }
    }
    false
}

fn is_proc_form(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    match call_method_name(source, parent) {
        Some(b"proc") => call_receiver(parent).is_none(),
        Some(b"new") => call_receiver(parent).is_some_and(|r| is_const_named(source, r, b"Proc")),
        _ => false,
    }
}

fn offense_kind(source: &SourceFile, node: Node<'_>) -> &'static str {
    if is_lambda_form(source, node) {
        "lambda"
    } else {
        "proc"
    }
}

fn body_span(stmt: Node<'_>) -> (usize, usize) {
    stmt.child_by_field_name("body").map_or_else(
        || (stmt.start_byte(), stmt.end_byte()),
        |b| (b.start_byte(), b.end_byte()),
    )
}

fn expand_single_line(bytes: &[u8], whole: Node<'_>, body_range: (usize, usize)) -> (usize, usize) {
    // Single line: body plus surrounding horizontal space.
    let mut s = body_range.0;
    while s > whole.start_byte() && matches!(bytes[s - 1], b' ' | b'\t') {
        s -= 1;
    }
    let mut e = body_range.1;
    while e < whole.end_byte() && matches!(bytes[e], b' ' | b'\t') {
        e += 1;
    }
    (s, e)
}

fn expand_multiline(bytes: &[u8], body_range: (usize, usize)) -> (usize, usize) {
    // Multiline: whole body lines including the trailing newline.
    let mut s = body_range.0;
    while s > 0 && bytes[s - 1] != b'\n' {
        s -= 1;
    }
    let mut e = body_range.1;
    while e < bytes.len() && bytes[e] != b'\n' {
        e += 1;
    }
    (s, (e + 1).min(bytes.len()))
}

fn correction_span(source: &SourceFile, stmt: Node<'_>, whole: Node<'_>) -> (usize, usize) {
    expanded_span(source.as_bytes(), whole, body_span(stmt))
}

fn expanded_span(bytes: &[u8], whole: Node<'_>, body_range: (usize, usize)) -> (usize, usize) {
    if whole.start_position().row == whole.end_position().row {
        expand_single_line(bytes, whole, body_range)
    } else {
        expand_multiline(bytes, body_range)
    }
}

fn offense_span<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    // (whole construct, body-statement) — RuboCop reports the entire lambda/proc.
    let (whole, literal) = if node.kind() == "lambda" {
        let inner = node.child_by_field_name("body")?;
        (node, inner)
    } else {
        let parent = node.parent()?;
        (parent, node)
    };
    if is_lambda_form(source, node) || is_proc_form(source, node) {
        let stmt = sole_body(literal)?;
        if is_nil_literal(stmt) || keyword_returns_nil(stmt) {
            return Some((whole, stmt));
        }
    }
    None
}

impl Cop for NilLambda {
    fn name(&self) -> &'static str {
        "Style/NilLambda"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["lambda", "block", "do_block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((whole, stmt)) = offense_span(source, node) else {
            return;
        };
        let kind = offense_kind(source, node);
        let msg = format!("Use an empty {kind} instead of always returning nil.");
        let (line, col) = source.offset_to_line_col(whole.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        if let Some(corr) = corrections.as_deref_mut() {
            let (start, end) = correction_span(source, stmt, whole);
            corr.push(Correction {
                start,
                end,
                replacement: String::new(),
                cop_name: self.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NilLambda, "cops/style/nil_lambda");
}
