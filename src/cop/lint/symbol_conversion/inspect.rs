//! Ruby `Symbol#inspect` / string-plumbing for Lint/SymbolConversion.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

const OPERATOR_SYMBOLS: [&str; 30] = [
    "+", "-", "*", "/", "%", "**", "==", "===", "!=", "=~", "!~", "!", "<", "<=", ">", ">=", "<=>",
    "<<", ">>", "|", "&", "^", "&&", "||", "[]", "[]=", "~", "`", "+@", "-@",
];

pub(super) fn symbol_value(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "simple_symbol" => {
            Some(String::from_utf8_lossy(&node_bytes(source, node)[1..]).into_owned())
        }
        "delimited_symbol" => content_text(source, node),
        _ => None,
    }
}

pub(super) fn content_text(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let mut cur = node.walk();
    let value: Vec<u8> = node
        .named_children(&mut cur)
        .filter(|c| c.kind() == "string_content")
        .flat_map(|c| node_bytes(source, c).to_vec())
        .collect();
    Some(String::from_utf8_lossy(&value).into_owned())
}

/// Ruby `Symbol#inspect` for common cases.
pub(super) fn symbol_inspect(value: &str) -> String {
    if bare_inspect(value) {
        format!(":{value}")
    } else {
        let mut out = String::from(":\"");
        for c in value.chars() {
            match c {
                '\\' => out.push_str("\\\\"),
                '"' => out.push_str("\\\""),
                '\n' => out.push_str("\\n"),
                '\t' => out.push_str("\\t"),
                '\r' => out.push_str("\\r"),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }
}

/// Bare-print rules (probed against ruby 4.0 `Symbol#inspect`, the runtime
/// the reference reports under): operator names, and identifier-shaped names
/// — unicode letters/digits plus `_`, optionally with ONE trailing
/// `?`/`!`/`=` on plain and `$`-global names but never on `@`/`@@`-prefixed
/// ones. `::` paths (`Foo::Bar`) and anything else print quoted.
fn bare_inspect(value: &str) -> bool {
    if OPERATOR_SYMBOLS.contains(&value) {
        return true;
    }
    if value.is_empty() {
        return false;
    }
    if let Some(rest) = value.strip_prefix("@@").or_else(|| value.strip_prefix('@')) {
        return bare_word(rest, false);
    }
    if let Some(rest) = value.strip_prefix('$') {
        return bare_word(rest, true);
    }
    bare_word(value, true)
}

fn bare_word(value: &str, suffix: bool) -> bool {
    let body = if suffix {
        value.strip_suffix(['?', '!', '=']).unwrap_or(value)
    } else {
        value
    };
    let mut chars = body.chars();
    match chars.next() {
        Some(c) if c.is_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_alphanumeric() || c == '_')
}

/// Reference `properly_quoted?`.
pub(super) fn properly_quoted(style: &str, node_source: &str, value: &str) -> bool {
    if style == "strict"
        && (!node_source.contains('"') && !node_source.contains('\'') || value.ends_with('='))
    {
        return true;
    }
    node_source == value || node_source.replace('"', "\\\"").replace('\'', "\"") == value
}

/// Reference `requires_quotes?`.
pub(super) fn requires_quotes(value: &str) -> bool {
    value.ends_with('=') || symbol_inspect(value).starts_with(":\"")
}
