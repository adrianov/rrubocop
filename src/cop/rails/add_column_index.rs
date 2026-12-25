//! Rails/AddColumnIndex — `add_column` ignores an `index` key; use `add_index`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct AddColumnIndex;

const MSG: &str = "`add_column` does not accept an `index` key, use `add_index` instead.";

/// Hash-style key (`index:`, `:index =>`, `"index" =>`) normalized to `index`.
fn pair_key(source: &SourceFile, pair: Node<'_>) -> Option<String> {
    let key = pair
        .child_by_field_name("key")
        .or_else(|| pair.named_child(0))?;
    match key.kind() {
        "hash_key_symbol" | "simple_symbol" => Some(symbol_key_text(source, key)),
        "string" => string_key_text(source, key),
        _ => None,
    }
}

/// Symbol key text with the leading `:` stripped.
fn symbol_key_text(source: &SourceFile, key: Node<'_>) -> String {
    let bytes = source.as_bytes();
    let text = &bytes[key.start_byte()..key.end_byte()];
    String::from_utf8_lossy(text.strip_prefix(b":").unwrap_or(text)).into_owned()
}

/// Quoted string key text via its `string_content` child.
fn string_key_text(source: &SourceFile, key: Node<'_>) -> Option<String> {
    let mut cur = key.walk();
    key.named_children(&mut cur)
        .find(|c| c.kind() == "string_content")
        .map(|c| node_text(source, c))
}

fn pair_value<'a>(pair: Node<'a>) -> Option<Node<'a>> {
    pair.child_by_field_name("value").or_else(|| pair.named_child(1))
}

/// Pairs contributed by an argument: direct trailing pairs or an explicit hash.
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

fn index_pair<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Option<Node<'a>>)> {
    let args = argument_nodes(node);
    if args.len() < 3 || call_method_name(source, node) != Some(b"add_column") {
        return None;
    }
    for arg in &args[2..] {
        for pair in pairs_in_arg(*arg) {
            if pair_key(source, pair).as_deref() == Some("index") {
                return Some((pair, pair_value(pair)));
            }
        }
    }
    None
}

/// Remove the pair together with its left comma and surrounding space.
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

/// Trimmed options text of an inline `{ ... }` hash value.
fn inline_hash(source: &SourceFile, value: Option<Node<'_>>) -> Option<String> {
    let v = value?;
    if v.kind() != "hash" {
        return None;
    }
    let inner = node_text(source, v);
    Some(inner[1..inner.len() - 1].trim().to_string())
}

/// Replacement `add_index` call text mirroring the removed `index:` pair.
fn add_index_text(source: &SourceFile, node: Node<'_>, value: Option<Node<'_>>) -> String {
    let args = argument_nodes(node);
    let mut text = format!(
        "add_index {}, {}",
        node_text(source, args[0]),
        node_text(source, args[1])
    );
    if let Some(options) = inline_hash(source, value) {
        text.push_str(&format!(", {options}"));
    }
    text
}

fn check_send(
    cop: &AddColumnIndex,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some((pair, value)) = index_pair(source, node) else {
        return;
    };
    let add_index = add_index_text(source, node, value);
    let hit = Hit::node(pair, MSG.to_string())
        .edit(removal_start(source, pair), pair.end_byte(), "")
        .edit(node.end_byte(), node.end_byte(), format!("\n{add_index}"));
    emit_opt(cop, source, Some(hit), diagnostics, corrections);
}

impl Cop for AddColumnIndex {
    fn name(&self) -> &'static str {
        "Rails/AddColumnIndex"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["db/**/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"add_column"]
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
    crate::cop_fixture_tests!(AddColumnIndex, "cops/rails/add_column_index");
}
