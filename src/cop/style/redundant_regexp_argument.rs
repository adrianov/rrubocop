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

/// RuboCop `LITERAL_REGEX` non-literal escape tails: `\\[^AbBdDgGhHkpPRwWXsSzZ0-9]` is still literal.
const META_ESCAPE: &[u8] = b"AbBdDgGhHkpPRwWXsSzZ0-9";

/// String escapes RuboCop keeps when rewriting `/…/` → a string (see `STR_SPECIAL_CHARS`).
fn str_special_escape(esc: u8) -> bool {
    matches!(
        esc,
        b'a' | b'c' | b'C' | b'e' | b'f' | b'M' | b'n' | b'"' | b'\'' | b'\\' | b't' | b'b'
            | b'r' | b'u' | b'v' | b'x' | b'0'..=b'7'
    )
}

fn is_plain_literal(c: u8) -> bool {
    // RuboCop: `[\w\s\-,"'!#%&<>=;:`~/]`
    matches!(
        c,
        b'a'..=b'z'
            | b'A'..=b'Z'
            | b'0'..=b'9'
            | b'_'
            | b' '
            | b'\t'
            | b'\n'
            | b'\r'
            | b'-'
            | b','
            | b'"'
            | b'\''
            | b'!'
            | b'#'
            | b'%'
            | b'&'
            | b'<'
            | b'>'
            | b'='
            | b';'
            | b':'
            | b'`'
            | b'~'
            | b'/'
    )
}

fn has_meta(body: &[u8]) -> bool {
    let mut i = 0;
    while i < body.len() {
        if body[i] == b'\\' {
            if i + 1 >= body.len() || META_ESCAPE.contains(&body[i + 1]) {
                return true;
            }
            i += 2;
        } else if is_plain_literal(body[i]) {
            i += 1;
        } else {
            return true;
        }
    }
    false
}

fn rewrite_body(body: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < body.len() {
        if body[i] == b'\\' && i + 1 < body.len() {
            let esc = body[i + 1];
            if str_special_escape(esc) {
                out.push('\\');
            }
            out.push(esc as char);
            i += 2;
        } else {
            out.push(body[i] as char);
            i += 1;
        }
    }
    out
}

fn quote_prefer(out: &str) -> String {
    if out.contains('\\') && !out.contains('\'') {
        format!("\"{out}\"")
    } else if out.contains('\'') {
        format!("\"{}\"", out.replace('"', "\\\""))
    } else {
        format!("'{out}'")
    }
}

fn prefer_string(body: &[u8]) -> String {
    quote_prefer(&rewrite_body(body))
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
