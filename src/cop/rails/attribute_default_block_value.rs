//! Rails/AttributeDefaultBlockValue — pass mutable/derived defaults via a block.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct AttributeDefaultBlockValue;

const MSG: &str = "Pass method in a block to `:default` option.";

/// Hash-style key (`default:`, `:default =>`, `"default" =>`) normalized to `default`.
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

fn default_value<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    for arg in argument_nodes(node) {
        for pair in pairs_in_arg(arg) {
            if pair_key(source, pair).as_deref() == Some("default") {
                return pair
                    .child_by_field_name("value")
                    .or_else(|| pair.named_child(1));
            }
        }
    }
    None
}

fn check_attribute(
    cop: &AttributeDefaultBlockValue,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(value) = default_value(source, node) else {
        return;
    };
    if !matches!(value.kind(), "call" | "command" | "command_call" | "array" | "hash") {
        return;
    }
    let corrected = format!("-> {{ {} }}", node_text(source, value));
    emit_opt(
        cop,
        source,
        Some(
            Hit::node(value, MSG.to_string())
                .edit(value.start_byte(), value.end_byte(), corrected),
        ),
        diagnostics,
        corrections,
    );
}

impl Cop for AttributeDefaultBlockValue {
    fn name(&self) -> &'static str {
        "Rails/AttributeDefaultBlockValue"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/app/models/**/*"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"attribute"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if call_method_name(source, node) != Some(b"attribute")
            || node.child_by_field_name("receiver").is_some()
        {
            return;
        }
        check_attribute(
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
    crate::cop_fixture_tests!(
        AttributeDefaultBlockValue,
        "cops/rails/attribute_default_block_value"
    );
}
