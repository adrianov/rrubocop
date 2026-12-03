//! Style/RedundantRegexpArgument — deterministic `/f/` → `'f'` for string methods.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes, node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantRegexpArgument;

const METHODS: &[&[u8]] = &[
    b"byteindex", b"byterindex", b"gsub", b"gsub!", b"partition", b"rpartition", b"scan",
    b"split", b"start_with?", b"sub", b"sub!",
];

fn slash_body_flags(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    if !bytes.starts_with(b"/") || bytes.len() < 2 {
        return None;
    }
    let mut end = bytes.len() - 1;
    while end > 1 && bytes[end] != b'/' {
        end -= 1;
    }
    (end > 1).then_some((&bytes[1..end], &bytes[end + 1..]))
}

fn has_meta(body: &[u8]) -> bool {
    let mut i = 0;
    while i < body.len() {
        match body[i] {
            b'\\' if i + 1 < body.len() => i += 2,
            b'.' | b'*' | b'+' | b'?' | b'[' | b']' | b'(' | b')' | b'{' | b'}' | b'|'
            | b'^' | b'$' => return true,
            _ => i += 1,
        }
    }
    false
}

fn prefer_string(body: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < body.len() {
        if body[i] == b'\\' && i + 1 < body.len() {
            out.push(body[i + 1] as char);
            i += 2;
        } else {
            out.push(body[i] as char);
            i += 1;
        }
    }
    if out.contains('\'') {
        format!("\"{}\"", out.replace('"', "\\\""))
    } else {
        format!("'{out}'")
    }
}

fn deterministic_body(source: &SourceFile, arg: Node<'_>) -> Option<String> {
    let (body, flags) = slash_body_flags(node_bytes(source, arg))?;
    if !flags.is_empty() || body == b" " || has_meta(body) {
        return None;
    }
    Some(prefer_string(body))
}

fn regexp_arg<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, String)> {
    let method = call_method_name(source, node)?;
    if !METHODS.contains(&method) {
        return None;
    }
    let arg = argument_nodes(node).first().copied()?;
    if arg.kind() != "regex" {
        return None;
    }
    Some((arg, deterministic_body(source, arg)?))
}

impl Cop for RedundantRegexpArgument {
    fn name(&self) -> &'static str {
        "Style/RedundantRegexpArgument"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        METHODS
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((arg, prefer)) = regexp_arg(source, node) else {
            return;
        };
        let current = node_text(source, arg);
        let (line, col) = source.offset_to_line_col(arg.start_byte());
        let mut diag = self.diagnostic(
            source,
            line,
            col,
            format!("Use string `{prefer}` as argument instead of regexp `{current}`."),
        );
        if push_replace(
            &mut corrections,
            arg.start_byte(),
            arg.end_byte(),
            prefer,
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantRegexpArgument, "cops/style/redundant_regexp_argument");
}
