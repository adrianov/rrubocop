//! Rails/ResponseParsedBody — prefer `response.parsed_body` to custom parsing
//! of `response.body`.
//!
//! Reference: rubocop-rails 2.32.0 Rails/ResponseParsedBody.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, is_const_named, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ResponseParsedBody;

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

/// `(send (send nil? :response) :body)` — exactly `response.body`.
fn is_response_body(source: &SourceFile, node: Node<'_>) -> bool {
    if !is_call_kind(node.kind()) || call_method_name(source, node) != Some(b"body") {
        return false;
    }
    let Some(recv) = call_receiver(node) else {
        return false;
    };
    recv.kind() == "identifier" && node_bytes(source, recv) == b"response"
}

/// `JSON.parse(response.body)` — receiver `JSON` from root or cbase scope.
fn json_parse(source: &SourceFile, node: Node<'_>) -> bool {
    if call_method_name(source, node) != Some(b"parse") {
        return false;
    }
    if argument_nodes(node).len() != 1 {
        return false;
    }
    let Some(recv) = call_receiver(node) else {
        return false;
    };
    is_const_named(source, recv, b"JSON") && is_response_body(source, argument_nodes(node)[0])
}

/// Scope chain above the module ends in `Nokogiri`.
fn nokogiri_scope(source: &SourceFile, kids: &[Node<'_>]) -> bool {
    kids.iter()
        .take(kids.len() - 1)
        .any(|k| match k.kind() {
            "constant" => node_bytes(source, *k) == b"Nokogiri",
            "scope_resolution" => k
                .child_by_field_name("name")
                .is_some_and(|n| node_bytes(source, n) == b"Nokogiri"),
            _ => false,
        })
}

/// `Nokogiri::<module>.parse` call: method `parse`, scope-resolution receiver.
fn nokogiri_parse_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if call_method_name(source, node) != Some(b"parse") {
        return None;
    }
    let args = argument_nodes(node);
    if args.len() != 1 {
        return None;
    }
    let recv = call_receiver(node)?;
    if recv.kind() != "scope_resolution" {
        return None;
    }
    Some((recv, args[0]))
}

/// `(const (const {nil? cbase} :Nokogiri) ${:HTML :HTML5})` — module name.
fn nokogiri_html_scope(source: &SourceFile, recv: Node<'_>) -> Option<String> {
    let mut cur = recv.walk();
    let kids: Vec<Node<'_>> = recv.named_children(&mut cur).collect();
    let name = kids.last()?;
    let module_name = String::from_utf8_lossy(node_bytes(source, *name)).into_owned();
    if module_name != "HTML" && module_name != "HTML5" {
        return None;
    }
    if !nokogiri_scope(source, &kids) {
        return None;
    }
    Some(module_name)
}

/// `Nokogiri::HTML.parse(response.body)` / `HTML5`; returns the module name.
fn nokogiri_parse(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let (recv, arg) = nokogiri_parse_call(source, node)?;
    let module_name = nokogiri_html_scope(source, recv)?;
    if !is_response_body(source, arg) {
        return None;
    }
    Some(module_name)
}

fn check_call(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let msg = if json_parse(source, node) {
        "Prefer `response.parsed_body` to `JSON.parse(response.body)`.".to_string()
    } else if let Some(module) = nokogiri_parse(source, node) {
        format!("Prefer `response.parsed_body` to `Nokogiri::{module}.parse(response.body)`.")
    } else {
        return;
    };
    let mut hit = Hit::new(node.start_byte(), node.end_byte(), msg);
    hit.edits.push((
        node.start_byte(),
        node.end_byte(),
        "response.parsed_body".to_string(),
    ));
    emit_opt(cop, source, Some(hit), diagnostics, corrections);
}

impl Cop for ResponseParsedBody {
    fn name(&self) -> &'static str {
        "Rails/ResponseParsedBody"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn default_include(&self) -> &'static [&'static str] {
        &[
            "**/spec/controllers/**/*.rb",
            "**/spec/requests/**/*.rb",
            "**/test/controllers/**/*.rb",
            "**/test/integration/**/*.rb",
        ]
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"parse"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_call(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ResponseParsedBody, "cops/rails/response_parsed_body");
}
