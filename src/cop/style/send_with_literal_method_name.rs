//! Style/SendWithLiteralMethodName — `public_send(:literal)` direct call instead.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SendWithLiteralMethodName;

const RESTRICT: [&[u8]; 3] = [b"public_send", b"send", b"__send__"];

const RESERVED_WORDS: [&[u8]; 38] = [
    b"BEGIN",
    b"END",
    b"alias",
    b"and",
    b"begin",
    b"break",
    b"case",
    b"class",
    b"def",
    b"defined?",
    b"do",
    b"else",
    b"elsif",
    b"end",
    b"ensure",
    b"false",
    b"for",
    b"if",
    b"in",
    b"module",
    b"next",
    b"nil",
    b"not",
    b"or",
    b"redo",
    b"rescue",
    b"retry",
    b"return",
    b"self",
    b"super",
    b"then",
    b"true",
    b"undef",
    b"unless",
    b"until",
    b"when",
    b"while",
    b"yield",
];

fn identifier_head_tail(head: &[u8]) -> bool {
    match head.split_first() {
        Some((first, rest)) => {
            let ok_first = first.is_ascii_alphabetic() || *first == b'_';
            ok_first && rest.iter().all(|&b| b.is_ascii_alphanumeric() || b == b'_')
        }
        None => false,
    }
}

/// `\A[a-zA-Z_][a-zA-Z0-9_]*[!?]?\z`
fn identifier_method_name(name: &[u8]) -> bool {
    let (head, last) = match name.split_last() {
        Some((last, rest)) if *last == b'!' || *last == b'?' => (rest, true),
        Some(_) => (name, false),
        None => return false,
    };
    let _ = last;
    identifier_head_tail(head)
}

fn unescape_single(body: Vec<u8>) -> Vec<u8> {
    // Single-quoted: only `\\` and `\'` are escapes.
    let mut out = Vec::with_capacity(body.len());
    let mut bytes = body.as_slice();
    while let Some(pos) = bytes.iter().position(|&b| b == b'\\') {
        out.extend_from_slice(&bytes[..pos]);
        match bytes.get(pos + 1) {
            Some(&b'\\') | Some(&b'\'') => out.push(bytes[pos + 1]),
            _ => out.push(b'\\'),
        }
        bytes = &bytes[pos + 2..];
    }
    out.extend_from_slice(bytes);
    out
}

/// Bytes of a plain (non-interpolated) string literal, escapes resolved.
fn plain_string_bytes(source: &SourceFile, arg: Node<'_>) -> Option<Vec<u8>> {
    let mut has_interpolation = false;
    let mut body = Vec::new();
    let mut cur = arg.walk();
    for child in arg.children(&mut cur) {
        if child.kind() == "string_content" {
            body.extend_from_slice(node_bytes(source, child));
        } else if child.is_named() {
            has_interpolation = true;
        }
    }
    (!has_interpolation).then(|| {
        if node_bytes(source, arg).first() == Some(&b'\'') {
            unescape_single(body)
        } else {
            body
        }
    })
}

/// Static name value of a plain `sym`/`str` literal argument
/// (interpolated strings carry no static name).
fn literal_name(source: &SourceFile, arg: Node<'_>) -> Option<Vec<u8>> {
    match arg.kind() {
        "simple_symbol" => Some(node_bytes(source, arg)[1..].to_vec()),
        "string" => plain_string_bytes(source, arg),
        _ => None,
    }
}

fn flagged_name(source: &SourceFile, arg: Node<'_>) -> Option<Vec<u8>> {
    let name = literal_name(source, arg)?;
    (identifier_method_name(&name) && !RESERVED_WORDS.contains(&name.as_slice())).then_some(name)
}

fn offense(
    source: &SourceFile,
    node: Node<'_>,
    allow_send: bool,
) -> Option<(Vec<u8>, usize, usize, usize, usize)> {
    let method = call_method_name(source, node)?;
    if !RESTRICT.contains(&method) || (allow_send && method != b"public_send") {
        return None;
    }
    let args = argument_nodes(node);
    let name = flagged_name(source, *args.first()?)?;
    let (sel_start, sel_end, first_start, tail_end) = send_offense_span(node, &args)?;
    Some((name, sel_start, sel_end, first_start, tail_end))
}

fn send_offense_span(node: Node<'_>, args: &[Node<'_>]) -> Option<(usize, usize, usize, usize)> {
    let selector = node.child_by_field_name("method")?;
    let second = args.get(1).map(|n| n.start_byte());
    Some((
        selector.start_byte(),
        selector.end_byte(),
        args[0].start_byte(),
        second.unwrap_or(node.end_byte()),
    ))
}

fn push_send_corrections(
    corr: &mut Vec<Correction>,
    sel_start: usize,
    sel_end: usize,
    first_start: usize,
    tail_end: usize,
    offense_end: usize,
    name: &str,
    cop_name: &'static str,
) {
    if tail_end == offense_end {
        // Single argument: replace the whole `public_send(:name)` span.
        corr.push(Correction {
            start: sel_start,
            end: offense_end,
            replacement: name.to_string(),
            cop_name,
            cop_index: 0,
        });
    } else {
        // `send(:name, a, b)` → `send_name...`: rename, drop the literal.
        corr.push(Correction {
            start: sel_start,
            end: sel_end,
            replacement: name.to_string(),
            cop_name,
            cop_index: 0,
        });
        corr.push(Correction {
            start: first_start,
            end: tail_end,
            replacement: String::new(),
            cop_name,
            cop_index: 0,
        });
    }
}

fn send_offense_diag(
    cop: &SendWithLiteralMethodName,
    source: &SourceFile,
    node: Node<'_>,
    sel_start: usize,
    name: &str,
) -> Diagnostic {
    let msg = format!("Use `{name}` method call directly instead.");
    let (line, col) = source.offset_to_line_col(sel_start);
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = node.end_byte() - sel_start;
    diag
}

impl Cop for SendWithLiteralMethodName {
    fn name(&self) -> &'static str {
        "Style/SendWithLiteralMethodName"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"public_send", b"send", b"__send__"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let allow_send = config.get_bool("AllowSend", true);
        let Some((name, sel_start, sel_end, first_start, tail_end)) =
            offense(source, node, allow_send)
        else {
            return;
        };
        let name = String::from_utf8_lossy(&name).into_owned();
        let mut diag = send_offense_diag(self, source, node, sel_start, &name);
        if let Some(corr) = corrections.as_deref_mut() {
            push_send_corrections(
                corr,
                sel_start,
                sel_end,
                first_start,
                tail_end,
                node.end_byte(),
                &name,
                self.name(),
            );
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        SendWithLiteralMethodName,
        "cops/style/send_with_literal_method_name"
    );
}
