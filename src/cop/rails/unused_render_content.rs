//! Rails/UnusedRenderContent — body content with a non-content status.
//!
//! Reference: rubocop-rails 2.32.0 Rails/UnusedRenderContent.
//! Rendering content alongside a 1xx/204/205/304 status drops the body.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct UnusedRenderContent;

const MSG: &str = "Do not specify body content for a response with a non-content status code";

/// 1xx codes plus 204/205/304 that Rack gives status symbols.
const NON_CONTENT_STATUS_CODES: &[u16] = &[100, 101, 102, 103, 204, 205, 304];
const NON_CONTENT_STATUSES: &[&[u8]] = &[
    b"continue",
    b"switching_protocols",
    b"processing",
    b"early_hints",
    b"no_content",
    b"reset_content",
    b"not_modified",
];

const BODY_OPTIONS: &[&[u8]] = &[
    b"action",
    b"body",
    b"content_type",
    b"file",
    b"html",
    b"inline",
    b"json",
    b"js",
    b"layout",
    b"plain",
    b"raw",
    b"template",
    b"text",
    b"xml",
];

fn hash_pairs<'a>(node: Node<'a>) -> Option<Vec<Node<'a>>> {
    let mut cur = node.walk();
    Some(
        node.named_children(&mut cur)
            .filter(|c| c.kind() == "pair")
            .collect(),
    )
}

/// Render kwargs: explicit `hash` argument or trailing `pair` run.
fn render_pairs<'a>(node: Node<'a>) -> Option<Vec<Node<'a>>> {
    if let Some(first) = argument_nodes(node).first() {
        if first.kind() == "hash" {
            return hash_pairs(*first);
        }
    }
    let pairs: Vec<Node<'a>> = argument_nodes(node)
        .iter()
        .filter(|a| a.kind() == "pair")
        .map(|a| *a)
        .collect();
    (!pairs.is_empty()).then_some(pairs)
}

fn pair_key<'a>(source: &'a SourceFile, pair: Node<'a>) -> Option<&'a [u8]> {
    let key = pair.child_by_field_name("key")?;
    let bytes = node_bytes(source, key);
    match key.kind() {
        "hash_key_symbol" | "simple_symbol" | "symbol" => {
            Some(bytes.strip_prefix(b":").unwrap_or(bytes))
        }
        "string" => {
            let mut cur = key.walk();
            key.named_children(&mut cur)
                .find(|c| c.kind() == "string_content")
                .map(|c| node_bytes(source, c))
        }
        _ => None,
    }
}

fn pair_value<'a>(source: &'a SourceFile, pair: Node<'a>) -> Option<(&'a [u8], Node<'a>)> {
    let value = pair.child_by_field_name("value")?;
    Some((node_bytes(source, value), value))
}

fn is_non_content_status(source: &SourceFile, pair: Node<'_>) -> bool {
    let Some(key) = pair_key(source, pair) else {
        return false;
    };
    if key != b"status" {
        return false;
    }
    let Some((bytes, value)) = pair_value(source, pair) else {
        return false;
    };
    match value.kind() {
        "simple_symbol" | "symbol" => {
            let name = bytes.strip_prefix(b":").unwrap_or(bytes);
            NON_CONTENT_STATUSES.contains(&name)
        }
        "integer" => std::str::from_utf8(bytes)
            .ok()
            .and_then(|s| s.parse::<u16>().ok())
            .is_some_and(|code| NON_CONTENT_STATUS_CODES.contains(&code)),
        _ => false,
    }
}

fn is_body_option(source: &SourceFile, pair: Node<'_>) -> bool {
    pair_key(source, pair).is_some_and(|key| BODY_OPTIONS.contains(&key))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if call_method_name(source, node) != Some(b"render") || call_receiver(node).is_some() {
        return None;
    }
    let pairs = render_pairs(node)?;
    if !pairs.iter().any(|p| is_non_content_status(source, *p)) {
        return None;
    }
    body_offense(source, node, &pairs)
}

/// Flag the first body-content pair, else the string/sym content argument.
fn body_offense(source: &SourceFile, node: Node<'_>, pairs: &[Node<'_>]) -> Option<Hit> {
    body_pair_offense(source, pairs).or_else(|| content_arg_offense(node))
}

fn body_pair_offense(source: &SourceFile, pairs: &[Node<'_>]) -> Option<Hit> {
    let body = *pairs.iter().find(|p| is_body_option(source, **p))?;
    Some(Hit::node(body, MSG.to_string()))
}

fn content_arg_offense(node: Node<'_>) -> Option<Hit> {
    let first = *argument_nodes(node).first()?;
    let content = matches!(first.kind(), "string" | "simple_symbol" | "symbol");
    content.then(|| Hit::node(first, MSG.to_string()))
}

impl Cop for UnusedRenderContent {
    fn name(&self) -> &'static str {
        "Rails/UnusedRenderContent"
    }

    fn default_severity(&self) -> crate::diagnostic::Severity {
        crate::diagnostic::Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"render"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(self, source, offense(source, node), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UnusedRenderContent, "cops/rails/unused_render_content");
}
