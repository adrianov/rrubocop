//! Style/RedundantFormat — redundant `format`/`sprintf` calls.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_format.rb

mod format_string;
mod inline;

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_text, push_replace,
};
use crate::cop::{Cop, CopConfig, Diagnostic};
use crate::correction::Correction;
use crate::parse::source::SourceFile;


pub struct RedundantFormat;

fn msg(prefer: &str, method: &[u8]) -> String {
    format!(
        "Use `{}` directly instead of `{}`.",
        prefer,
        String::from_utf8_lossy(method)
    )
}

const ACCEPTABLE_LITERALS: &[&str] = &[
    "string", "simple_symbol", "symbol", "integer", "float", "true", "false", "nil", "rational",
    "complex",
];

fn acceptable_literal(node: Node<'_>) -> bool {
    ACCEPTABLE_LITERALS.contains(&node.kind())
        || (node.kind() == "string" && !has_kind(node, "interpolation"))
}

fn has_kind(node: Node<'_>, kind: &str) -> bool {
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if child.kind() == kind || has_kind(child, kind) {
            return true;
        }
    }
    false
}

fn kernel_receiver(source: &SourceFile, node: Node<'_>) -> bool {
    match call_receiver(node) {
        None => true,
        Some(recv) => is_const_named(source, recv, b"Kernel"),
    }
}

/// First offense shape: `format('literal')` / `format(CONST)` / `format("x#{y}")`.
fn single_value<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let args = argument_nodes(node);
    let [only] = args.as_slice() else {
        return None;
    };
    if !literal_arg_shape(only) || !kernel_receiver(source, node) {
        return None;
    }
    Some(*only)
}

/// Plain string, interpolated string, or constant argument.
fn literal_arg_shape(only: &Node<'_>) -> bool {
    if only.kind() != "string" {
        return matches!(only.kind(), "constant" | "scope_resolution");
    }
    true
}

fn has_splat(node: Node<'_>) -> bool {
    argument_nodes(node).iter().any(|a| a.kind().contains("splat"))
}

/// Plain (non-interpolated) string argument value.
pub(crate) fn plain_str(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if node.kind() != "string" || has_kind(node, "interpolation") {
        return None;
    }
    let mut out = String::new();
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        match child.kind() {
            "string_content" => out.push_str(&node_text(source, child)),
            "escape_sequence" => out.push_str(&unescape(&node_text(source, child))),
            _ => return None,
        }
    }
    Some(out)
}

fn unescape(seq: &str) -> String {
    match seq {
        "\\n" => "\n".into(),
        "\\t" => "\t".into(),
        "\\r" => "\r".into(),
        "\\\\" => "\\".into(),
        "\\\"" => "\"".into(),
        "\\'" => "'".into(),
        other => unescape_control(other),
    }
}

fn unescape_control(other: &str) -> String {
    match other {
        "\\a" => "\u{7}".into(),
        "\\b" => "\u{8}".into(),
        "\\f" => "\u{c}".into(),
        "\\v" => "\u{b}".into(),
        "\\e" => "\u{1b}".into(),
        "\\0" => "\0".into(),
        "\\s" => " ".into(),
        simple => simple.to_string(),
    }
}

fn detect(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize, String)> {
    let method = call_method_name(source, node)?;
    if !matches!(method, b"format" | b"sprintf") || !kernel_receiver(source, node) {
        return None;
    }
    if let Some(value) = single_value(source, node) {
        let replacement = node_text(source, value);
        return Some((node.start_byte(), node.end_byte(), replacement));
    }
    inline_path(source, node)
}

/// `format('key: %s', 'value')` — fully literal arguments get inlined.
fn inline_path(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize, String)> {
    let args = argument_nodes(node);
    let [first, rest @ ..] = args.as_slice() else {
        return None;
    };
    if rest.is_empty() || has_splat(node) {
        return None;
    }
    let string = plain_str(source, *first)?;
    let text = inline::inlined(source, *first, &string, rest)?;
    Some((node.start_byte(), node.end_byte(), text))
}

impl Cop for RedundantFormat {
    fn name(&self) -> &'static str {
        "Style/RedundantFormat"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"format", b"sprintf"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((start, end, replacement)) = detect(source, node) else {
            return;
        };
        let message = msg(
            &replacement,
            call_method_name(source, node).unwrap_or(b"format"),
        );
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, message);
        diag.highlight_length = end - start;
        if push_replace(&mut corrections, start, end, replacement, self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantFormat, "cops/style/redundant_format");
}
