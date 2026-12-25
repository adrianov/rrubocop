//! Rails/DotSeparatedKeys — dot-separated I18n keys instead of `:scope`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, is_const_named, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct DotSeparatedKeys;

const MSG: &str = "Use the dot-separated keys instead of specifying the `:scope` option.";

fn pair_key(source: &SourceFile, pair: Node<'_>) -> Option<String> {
    let key = pair
        .child_by_field_name("key")
        .or_else(|| pair.named_child(0))?;
    let text = node_text(source, key);
    let trimmed = text
        .strip_prefix(':')
        .unwrap_or(&text)
        .strip_suffix(':')
        .unwrap_or(&text);
    Some(trimmed.to_string())
}

fn pair_value<'a>(pair: Node<'a>) -> Option<Node<'a>> {
    pair.child_by_field_name("value").or_else(|| pair.named_child(1))
}

fn pairs_in_arg<'a>(arg: Node<'a>) -> Vec<Node<'a>> {
    match arg.kind() {
        "pair" => vec![arg],
        "hash" => {
            let mut cur = arg.walk();
            arg.named_children(&mut cur)
                .filter(|n| n.kind() == "pair")
                .collect()
        }
        _ => Vec::new(),
    }
}

fn scope_pair<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    let args = argument_nodes(node);
    let key_node = args.first()?;
    if !matches!(key_node.kind(), "simple_symbol" | "string") {
        return None;
    }
    for arg in &args[1..] {
        for pair in pairs_in_arg(*arg) {
            if pair_key(source, pair).as_deref() == Some("scope") {
                let value = pair_value(pair)?;
                return Some((*key_node, pair, value));
            }
        }
    }
    None
}

fn basic_literal_value(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "simple_symbol" => Some(symbol_text(source, node)),
        "string" => Some(string_content_text(source, node)),
        "integer" | "float" | "true" | "false" | "nil" => Some(node_text(source, node)),
        _ => None,
    }
}

/// Symbol text with the leading `:` stripped.
fn symbol_text(source: &SourceFile, node: Node<'_>) -> String {
    let bytes = node_bytes(source, node);
    String::from_utf8_lossy(bytes.strip_prefix(b":").unwrap_or(bytes)).into_owned()
}

/// Text of a string literal's `string_content` child.
fn string_content_text(source: &SourceFile, node: Node<'_>) -> String {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .find(|c| c.kind() == "string_content")
        .map(|c| node_text(source, c))
        .unwrap_or_default()
}

/// Every element of the scope (list) must be a literal.
fn convertible_scope(source: &SourceFile, value: Node<'_>) -> Option<Vec<String>> {
    if value.kind() == "array" {
        let mut cur = value.walk();
        let items = value.named_children(&mut cur);
        items.map(|item| basic_literal_value(source, item)).collect()
    } else {
        basic_literal_value(source, value).map(|v| vec![v])
    }
}

fn check_send(
    cop: &DotSeparatedKeys,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(method) = call_method_name(source, node) else {
        return;
    };
    if !matches!(method, b"translate" | b"t") || !i18n_receiver(source, node) {
        return;
    }
    let Some((key_node, _pair, value)) = scope_pair(source, node) else {
        return;
    };
    // The matcher only accepts an array or a single symbol as the scope value.
    if !matches!(value.kind(), "array" | "simple_symbol") {
        return;
    }
    let Some(parts) = convertible_scope(source, value) else {
        return;
    };
    let key = basic_literal_value(source, key_node).unwrap_or_default();
    let hit = dot_key_hit(source, key_node, value, &parts, &key);
    emit_opt(cop, source, Some(hit), diagnostics, corrections);
}

/// Drop the `scope:` pair and rewrite the key dot-separated.
fn dot_key_hit(
    source: &SourceFile,
    key_node: Node<'_>,
    value: Node<'_>,
    parts: &[String],
    key: &str,
) -> Hit {
    let start = removal_start(source, value);
    Hit::node(value, MSG.to_string())
        .edit(start, value.end_byte(), "")
        .edit(
            key_node.start_byte(),
            key_node.end_byte(),
            squeezed_key(parts, key),
        )
}

/// `translate`/`t` on bare or `I18n` receiver.
fn i18n_receiver(source: &SourceFile, node: Node<'_>) -> bool {
    match node.child_by_field_name("receiver") {
        None => true,
        Some(recv) => is_const_named(source, recv, b"I18n"),
    }
}

fn removal_start(source: &SourceFile, pair: Node<'_>) -> usize {
    let bytes = source.as_bytes();
    let mut start = pair.start_byte();
    while start > 0 && matches!(bytes[start - 1], b' ' | b'\t' | b'\n' | b'\r') {
        start -= 1;
    }
    if start > 0 && bytes[start - 1] == b',' {
        start -= 1;
    }
    start
}

fn squeezed_key(parts: &[String], key: &str) -> String {
    let mut out = String::new();
    let mut prev_dot = false;
    for ch in format!("'{}.{}'", parts.join("."), key).chars() {
        let is_dot = ch == '.';
        if !(is_dot && prev_dot) {
            out.push(ch);
        }
        prev_dot = is_dot;
    }
    out
}

impl Cop for DotSeparatedKeys {
    fn name(&self) -> &'static str {
        "Rails/DotSeparatedKeys"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"translate", b"t"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_send(
            self,
            source,
            node,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DotSeparatedKeys, "cops/rails/dot_separated_keys");
}
