//! Style/CollectionQuerying — prefer `any?` / `none?` / `one?` over `count`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct CollectionQuerying;

impl Cop for CollectionQuerying {
    fn name(&self) -> &'static str {
        "Style/CollectionQuerying"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "binary"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"positive?", b"zero?"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some((count_selector_start, replacement)) = analyze(source, node, config) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(count_selector_start);
        diagnostics.push(
            self.diagnostic(source, line, col, format!("Use `{replacement}` instead."))
        );
    }
}

fn analyze(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<(usize, &'static str)> {
    match node.kind() {
        "binary" => analyze_binary(source, node, config),
        _ => analyze_call(source, node, config),
    }
}

/// `collection.size == 0` style comparisons.
fn analyze_binary(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<(usize, &'static str)> {
    let op = anon_operator(source, node)?;
    let method: &str = std::str::from_utf8(&op).ok()?;
    let left = node.child_by_field_name("left")?;
    let value = int_value(source, node.child_by_field_name("right")?);
    let replacement = replacement_for(config, method, value)?;
    Some((count_selector(source, left)?, replacement))
}

/// `collection.count { ... }` style calls.
fn analyze_call(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<(usize, &'static str)> {
    let method: &str = std::str::from_utf8(call_method_name(source, node)?).ok()?;
    let receiver = call_receiver(node)?;
    let replacement = replacement_for(config, method, None)?;
    Some((count_selector(source, receiver)?, replacement))
}

fn replacement_for(
    config: &CopConfig,
    method: &str,
    value: Option<u64>,
) -> Option<&'static str> {
    let active_support = config
        .options
        .get("ActiveSupportExtensionsEnabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    match (method, value) {
        ("positive?", _) | (">", Some(0)) | ("!=", Some(0)) => Some("any?"),
        ("zero?", _) | ("==", Some(0)) => Some("none?"),
        ("==", Some(1)) => Some("one?"),
        (">", Some(1)) if active_support => Some("many?"),
        _ => None,
    }
}

/// The `count` call's selector byte offset; validates it is a bare `count`.
fn count_selector(source: &SourceFile, node: Node<'_>) -> Option<usize> {
    if !matches!(node.kind(), "call" | "command") {
        return None;
    }
    if call_method_name(source, node) != Some(b"count") {
        return None;
    }
    if call_receiver(node).is_none() {
        return None;
    }
    if !positional_args(node).is_empty() {
        return None;
    }
    Some(node.child_by_field_name("method")?.start_byte())
}

fn positional_args(node: Node<'_>) -> Vec<Node<'_>> {
    argument_nodes(node)
        .into_iter()
        .filter(|a| a.kind() != "block_argument")
        .collect()
}

fn anon_operator(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c).to_vec())
}

fn int_value(source: &SourceFile, node: Node<'_>) -> Option<u64> {
    if node.kind() != "integer" {
        return None;
    }
    std::str::from_utf8(node_bytes(source, node))
        .ok()?
        .parse()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(CollectionQuerying, "cops/style/collection_querying");
}
