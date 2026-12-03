//! Performance/UriDefaultParser — use `URI::DEFAULT_PARSER` instead of `URI::Parser.new`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, node_bytes, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct UriDefaultParser;

fn uri_const(source: &SourceFile, scope: Node<'_>) -> bool {
    match scope.kind() {
        "constant" => node_bytes(source, scope) == b"URI",
        "scope_resolution" => {
            scope
                .child_by_field_name("scope")
                .is_none_or(|s| s.kind() == "constant" && node_bytes(source, s) == b"::")
                && scope
                    .child_by_field_name("name")
                    .is_some_and(|n| node_bytes(source, n) == b"URI")
        }
        _ => false,
    }
}

fn uri_parser_recv(source: &SourceFile, node: Node<'_>) -> Option<bool> {
    if node.kind() != "scope_resolution" {
        return None;
    }
    let name = node.child_by_field_name("name")?;
    if node_bytes(source, name) != b"Parser" {
        return None;
    }
    let scope = node.child_by_field_name("scope")?;
    uri_const(source, scope).then(|| node_bytes(source, node).starts_with(b"::"))
}

fn bare_parser_new(source: &SourceFile, node: Node<'_>) -> Option<bool> {
    (call_method_name(source, node) == Some(b"new") && argument_nodes(node).is_empty())
        .then(|| call_receiver(node))
        .flatten()
        .and_then(|recv| uri_parser_recv(source, recv))
}

impl Cop for UriDefaultParser {
    fn name(&self) -> &'static str {
        "Performance/UriDefaultParser"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"new"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(cbase) = bare_parser_new(source, node) else {
            return;
        };
        let prefix = if cbase { "::" } else { "" };
        let msg = format!(
            "Use `{prefix}URI::DEFAULT_PARSER` instead of `{prefix}URI::Parser.new`."
        );
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        diag.corrected = push_replace(
            &mut corrections,
            node.start_byte(),
            node.end_byte(),
            format!("{prefix}URI::DEFAULT_PARSER"),
            self.name(),
        );
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UriDefaultParser, "cops/performance/uri_default_parser");
}
