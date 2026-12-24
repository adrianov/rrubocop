//! Regexp literal helpers (RegexpMetacharacter mixin + `Util` string helpers).

mod escapes;
mod literal;

use tree_sitter::Node;

use crate::cop::CopConfig;
use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

pub use escapes::interpret_string_escapes;
pub use literal::to_string_literal;

/// Trailing option letters of a `/.../flags` or `%r{...}flags` literal.
pub fn regex_flags(bytes: &[u8]) -> &[u8] {
    let mut i = bytes.len();
    while i > 0 && bytes[i - 1].is_ascii_alphabetic() {
        i -= 1;
    }
    &bytes[i..]
}

/// Body of a flag-free, interpolation-free regexp literal (`(regexp (str ..) (regopt))`).
pub fn literal_regex_body(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if node.kind() != "regex" || node_bytes(source, node).last()?.is_ascii_alphabetic() {
        return None;
    }
    let mut out = Vec::new();
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        match child.kind() {
            "string_content" | "escape_sequence" => out.extend_from_slice(node_bytes(source, child)),
            _ => return None,
        }
    }
    String::from_utf8(out).ok()
}

pub fn safe_multiline(config: &CopConfig) -> bool {
    config.get_bool("SafeMultiline", true)
}

/// `(?:LITERAL_REGEX)+` — one or more literal characters, no metacharacters.
pub fn deterministic_regex(body: &str) -> bool {
    let mut chars = body.chars();
    let mut count = 0;
    while let Some(ch) = chars.next() {
        let ok = if ch == '\\' {
            chars.next().is_some_and(|c| !"AbBdDgGhHkpPRwWXsSzZ0123456789".contains(c))
        } else {
            literal_char(ch)
        };
        if !ok {
            return false;
        }
        count += 1;
    }
    count > 0
}

pub fn literal_at_start(body: &str, safe_multiline: bool) -> bool {
    let rest = body.strip_prefix("\\A");
    let caret = if safe_multiline { None } else { body.strip_prefix('^') };
    rest.or(caret).is_some_and(deterministic_regex)
}

pub fn literal_at_end(body: &str, safe_multiline: bool) -> bool {
    let rest = body.strip_suffix("\\z");
    let dollar = if safe_multiline { None } else { body.strip_suffix('$') };
    rest.or(dollar).is_some_and(deterministic_regex)
}

pub fn drop_start_anchor(body: &str) -> &str {
    body.strip_prefix("\\A").unwrap_or(&body[1..])
}

pub fn drop_end_anchor(body: &str) -> &str {
    body.strip_suffix("\\z").unwrap_or(&body[..body.len() - 1])
}

fn literal_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric()
        || matches!(ch, '_' | ' ' | '\t' | '\r' | '\n' | '\x0b' | '\x0c')
        || "-,\"'!#%&<>=;:`~/".contains(ch)
}
