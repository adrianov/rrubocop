//! Lint/UriEscapeUnescape — obsolete `URI.escape` / `URI.unescape` and friends.
//!
//! Reference: rubocop 1.77.0 lib/rubocop/cop/lint/uri_escape_unescape.rb

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct UriEscapeUnescape;

const URI_ESCAPE_REPLACEMENTS: [&str; 3] = [
    "CGI.escape",
    "URI.encode_www_form",
    "URI.encode_www_form_component",
];
const URI_UNESCAPE_REPLACEMENTS: [&str; 3] = [
    "CGI.unescape",
    "URI.decode_www_form",
    "URI.decode_www_form_component",
];
const METHOD_NAMES: [&[u8]; 4] = [b"escape", b"encode", b"unescape", b"decode"];

/// `(const {nil? cbase} :URI)` — top-level `URI` or `::URI`.
fn uri_receiver<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, bool)> {
    let receiver = call_receiver(node)?;
    match receiver.kind() {
        "constant" if node_bytes(source, receiver) == b"URI" => Some((receiver, true)),
        "scope_resolution" if node_bytes(source, receiver) == b"::URI" => Some((receiver, false)),
        _ => None,
    }
}

fn replacements_for(method: &[u8]) -> &'static [&'static str; 3] {
    if method == b"escape" || method == b"encode" {
        &URI_ESCAPE_REPLACEMENTS
    } else {
        &URI_UNESCAPE_REPLACEMENTS
    }
}

fn message(top_level: bool, method: &[u8]) -> String {
    let double_colon = if top_level { "" } else { "::" };
    let uri_method = format!("{double_colon}URI.{}", String::from_utf8_lossy(method));
    let [a, b, c] = replacements_for(method);
    format!(
        "`{uri_method}` method is obsolete and should not be used. Instead, use `{a}`, `{b}` or `{c}` depending on your specific use case."
    )
}

impl Cop for UriEscapeUnescape {
    fn name(&self) -> &'static str {
        "Lint/UriEscapeUnescape"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &METHOD_NAMES
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(method) = call_method_name(source, node) else {
            return;
        };
        let Some((_, top_level)) = uri_receiver(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, message(top_level, method));
        diag.highlight_length = node.end_byte() - node.start_byte();
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UriEscapeUnescape, "cops/lint/uri_escape_unescape");
}
