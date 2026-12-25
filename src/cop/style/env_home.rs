//! Style/EnvHome — use `Dir.home` instead of `ENV['HOME']`.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/env_home.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EnvHome;

const MSG: &str = "Use `Dir.home` instead.";

fn is_env(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "constant" | "scope_resolution")
        && node_bytes(source, node) == b"ENV"
}

fn is_home_str(source: &SourceFile, node: Node<'_>) -> bool {
    // `'HOME'` / `"HOME"` — plain string whose content is exactly HOME.
    if node.kind() != "string" {
        return false;
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .filter(|c| c.kind() == "string_content")
        .all(|c| node_bytes(source, c) == b"HOME")
}

fn element_recv<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("receiver")
        .or_else(|| node.child_by_field_name("object"))
}

/// Index expressions of an `element_reference` (named children after receiver).
fn element_indices<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let Some(recv) = element_recv(node) else {
        return Vec::new();
    };
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.id() != recv.id())
        .collect()
}

fn env_home_element<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() != "element_reference" {
        return None;
    }
    let recv = element_recv(node)?;
    if !is_env(source, recv) {
        return None;
    }
    let indices = element_indices(node);
    if indices.len() != 1 || !is_home_str(source, indices[0]) {
        return None;
    }
    Some(node)
}

fn env_home_fetch<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node)? != b"fetch" {
        return None;
    }
    let recv = call_receiver(node)?;
    if !is_env(source, recv) {
        return None;
    }
    let args = argument_nodes(node);
    if args.first().is_none_or(|a| !is_home_str(source, *a)) {
        return None;
    }
    Some(node)
}

impl Cop for EnvHome {
    fn name(&self) -> &'static str {
        "Style/EnvHome"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["element_reference", "call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"fetch"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let matched = match node.kind() {
            "element_reference" => env_home_element(source, node),
            _ => env_home_fetch(source, node),
        };
        if matched.is_none() {
            return;
        }
        // Guard: two args with non-nil default are fine (parity: `arguments.count == 2`).
        let second = if node.kind() == "element_reference" {
            element_indices(node).get(1).copied()
        } else {
            argument_nodes(node).get(1).copied()
        };
        if second.is_some_and(|n| n.kind() != "nil") {
            return;
        }
        report(self, source, node, corrections, diagnostics);
    }
}

/// Diagnostic + `Dir.home` replacement for a flagged `ENV['HOME']`.
fn report(
    cop: &EnvHome,
    source: &SourceFile,
    node: Node<'_>,
    corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = node.end_byte() - node.start_byte();
    if let Some(corr) = corrections {
        corr.push(Correction {
            start: node.start_byte(),
            end: node.end_byte(),
            replacement: "Dir.home".into(),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EnvHome, "cops/style/env_home");
}
