//! Lint/UriRegexp — obsolete `URI.regexp`, prefer `make_regexp` on a parser.
//!
//! Reference: rubocop 1.77.0 lib/rubocop/cop/lint/uri_regexp.rb

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, method_node, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct UriRegexp;

fn node_text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

/// `(const {nil? cbase} :URI)` — top-level `URI` or `::URI`.
fn uri_receiver<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let receiver = call_receiver(node)?;
    match receiver.kind() {
        "constant" if node_bytes(source, receiver) == b"URI" => Some(b"URI"),
        "scope_resolution" if node_bytes(source, receiver) == b"::URI" => Some(b"::URI"),
        _ => None,
    }
}

fn first_argument(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let args = node.child_by_field_name("arguments")?;
    let mut cur = args.walk();
    args.named_children(&mut cur)
        .next()
        .map(|arg| node_text(source, arg))
}

fn report_obsolete(
    cop: &UriRegexp,
    source: &SourceFile,
    node: Node<'_>,
    preferred: &str,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let current = node_text(source, node);
    let selector = method_node(node).unwrap_or(node);
    let (line, col) = source.offset_to_line_col(selector.start_byte());
    let message =
        format!("`{current}` is obsolete and should not be used. Instead, use `{preferred}`.");
    let mut diag = cop.diagnostic(source, line, col, message);
    diag.highlight_length = selector.end_byte() - selector.start_byte();
    diag.corrected = push_replace(
        &mut corrections,
        node.start_byte(),
        node.end_byte(),
        preferred,
        cop.name(),
    );
    diagnostics.push(diag);
}

fn preferred_method(source: &SourceFile, node: Node<'_>, receiver: &[u8], version: f64) -> String {
    let parser = if version >= 3.4 {
        "RFC2396_PARSER"
    } else {
        "DEFAULT_PARSER"
    };
    let argument = first_argument(source, node)
        .map(|arg| format!("({arg})"))
        .unwrap_or_default();
    format!(
        "{}::{parser}.make_regexp{argument}",
        String::from_utf8_lossy(receiver)
    )
}

impl Cop for UriRegexp {
    fn name(&self) -> &'static str {
        "Lint/UriRegexp"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"regexp"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if call_method_name(source, node) != Some(b"regexp") {
            return;
        }
        let Some(receiver) = uri_receiver(source, node) else {
            return;
        };
        let version = config.get_f64("TargetRubyVersion", 2.7);
        let preferred = preferred_method(source, node, receiver, version);
        report_obsolete(self, source, node, &preferred, diagnostics, corrections.as_deref_mut());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UriRegexp, "cops/lint/uri_regexp");

    #[test]
    fn offense_ruby34_uses_rfc2396_parser() {
        let fixture = b"URI.regexp('http://example.com')\n";
        let mut config = CopConfig::default();
        config
            .options
            .insert("TargetRubyVersion".into(), serde_yml::from_str("3.4").unwrap());
        let diags = crate::testutil::run_cop_full_with_config(&UriRegexp, fixture, config);
        assert_eq!(diags.len(), 1);
        assert!(
            diags[0]
                .message
                .contains("URI::RFC2396_PARSER.make_regexp('http://example.com')"),
            "{}",
            diags[0].message
        );
    }
}
