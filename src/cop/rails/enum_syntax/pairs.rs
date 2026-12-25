//! Pair/option parsing subunit for Rails/EnumSyntax.

use tree_sitter::Node;

use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

pub(super) const OPTION_NAMES: [&str; 5] =
    ["prefix", "suffix", "scopes", "default", "instance_methods"];

pub(super) fn is_underscored_option(key_source: &str) -> bool {
    key_source.starts_with('_') && OPTION_NAMES.contains(&&key_source[1..])
}

/// Enum name for messages: symbol/string values unquoted, anything else verbatim.
pub(super) fn enum_name_value(source: &SourceFile, key: Node<'_>) -> String {
    match key.kind() {
        "hash_key_symbol" | "simple_symbol" => {
            node_text(source, key).trim_start_matches(':').to_string()
        }
        "string" => string_content(source, key).unwrap_or_else(|| node_text(source, key)),
        _ => node_text(source, key),
    }
}

/// Enum name for corrections: `:status` for symbols, double-quoted for strings.
pub(super) fn enum_name_literal(source: &SourceFile, key: Node<'_>) -> String {
    match key.kind() {
        "hash_key_symbol" | "simple_symbol" => format!(
            ":{}",
            node_text(source, key).trim_start_matches(':')
        ),
        "string" => match string_content(source, key) {
            Some(content) => format!("\"{}\"", content.replace('\\', "\\\\").replace('"', "\\\"")),
            None => node_text(source, key),
        },
        _ => node_text(source, key),
    }
}

pub(super) fn string_content<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<String> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| c.kind() == "string_content")
        .map(|c| node_text(source, c))
}

pub(super) fn pair_key(pair: Node<'_>) -> Option<Node<'_>> {
    pair.child_by_field_name("key").or_else(|| pair.named_child(0))
}

pub(super) fn pair_value(pair: Node<'_>) -> Option<Node<'_>> {
    pair.child_by_field_name("value").or_else(|| pair.named_child(1))
}

/// Keyword form: `enum status: {...}, _prefix: true` — every arg is a bare pair
/// (tree-sitter keeps kwargs as direct `pair` arguments, Parser wraps them in a hash).
pub(super) fn keyword_form<'a>(args: &[Node<'a>]) -> Option<Vec<Node<'a>>> {
    if args.is_empty() {
        return None;
    }
    if args.len() == 1 && args[0].kind() == "hash" {
        // `enum({...})` with explicit braces parses as a single hash argument.
        let mut cur = args[0].walk();
        let pairs: Vec<Node<'a>> = args[0]
            .children(&mut cur)
            .filter(|c| c.kind() == "pair")
            .collect();
        return Some(pairs);
    }
    if args.iter().all(|a| a.kind() == "pair") {
        Some(args.to_vec())
    } else {
        None
    }
}

/// Positional form: `enum :status, { a: 0 }, _prefix: true` — a key, values
/// literal (array/hash), then trailing option pairs.
pub(super) fn positional_values<'a>(args: &[Node<'a>]) -> Option<Node<'a>> {
    if args.len() < 2 {
        return None;
    }
    if args[0].kind() != "pair" && matches!(args[1].kind(), "array" | "hash") {
        Some(args[1])
    } else {
        None
    }
}

/// ≥2 non-option keys means several enums on one line: autocorrect is skipped.
pub(super) fn multiple_enum_definitions(source: &SourceFile, pairs: &[Node<'_>]) -> bool {
    pairs
        .iter()
        .filter_map(|p| pair_key(*p))
        .map(|k| node_text(source, k).trim_start_matches('_').to_string())
        .filter(|k| !OPTION_NAMES.contains(&k.as_str()))
        .count()
        >= 2
}

pub(super) fn corrected_options(source: &SourceFile, options: &[Node<'_>]) -> String {
    let mut parts = Vec::new();
    for pair in options {
        let Some(key) = pair_key(*pair) else { continue };
        let Some(value) = pair_value(*pair) else { continue };
        let name_src = node_text(source, key);
        let name = name_src.strip_prefix('_').unwrap_or(&name_src);
        parts.push(format!("{name}: {}", node_text(source, value)));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(", {}", parts.join(", "))
    }
}
