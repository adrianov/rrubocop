//! Style/EmptyMethod — compact vs expanded formatting of empty method definitions.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/empty_method.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyMethod;

const MSG_COMPACT: &str = "Put empty method definitions on a single line.";
const MSG_EXPANDED: &str = "Put the `end` of empty method definitions on the next line.";

fn empty_body(node: Node<'_>) -> bool {
    match node.child_by_field_name("body") {
        None => true,
        Some(body) => body.named_child_count() == 0,
    }
}

/// Approximate RuboCop `contains_comment?` over the definition's source range:
/// a `#` at line start or preceded by whitespace, followed by space/EOL.
fn contains_comment(text: &str) -> bool {
    let bytes = text.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b != b'#' || !hash_starts_comment(bytes, i) {
            continue;
        }
        let next = bytes.get(i + 1);
        if next.is_none() || matches!(next, Some(b' ') | Some(b'\t') | Some(b'\n')) {
            return true;
        }
    }
    false
}

/// `#` at line start or after whitespace counts as comment start.
fn hash_starts_comment(bytes: &[u8], i: usize) -> bool {
    let at_line_start = i == 0 || bytes[i - 1] == b'\n';
    let after_space = i > 0 && (bytes[i - 1] == b' ' || bytes[i - 1] == b'\t');
    at_line_start || after_space
}

fn method_name<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a str> {
    let name = node.child_by_field_name("name")?;
    std::str::from_utf8(node_bytes(source, name)).ok()
}

fn receiver_scope(source: &SourceFile, node: Node<'_>) -> String {
    match node.kind() {
        "singleton_method" => {
            let recv = node.child_by_field_name("object").map(|r| node_bytes(source, r));
            match recv {
                Some(b"self") => "self.".to_string(),
                Some(r) => format!("{}.", String::from_utf8_lossy(r)),
                None => String::new(),
            }
        }
        _ => String::new(),
    }
}

fn corrected(source: &SourceFile, node: Node<'_>, compact: bool) -> String {
    let scope = receiver_scope(source, node);
    let name = method_name(source, node).unwrap_or("");
    let args = node
        .child_by_field_name("parameters")
        .map(|p| node_bytes(source, p).to_vec());
    let arguments = args
        .as_deref()
        .map(arguments_text)
        .unwrap_or_default();
    let signature = format!("def {scope}{name}{arguments}");
    if compact {
        format!("{signature}; end")
    } else {
        let indent = " ".repeat(line_start_indent(source, node));
        format!("{signature}\n{indent}end")
    }
}

/// Message for a mismatched empty-method layout; None when layout matches style.
fn style_msg(node: Node<'_>, compact_style: bool) -> Option<&'static str> {
    let single_line = node.start_position().row == node.end_position().row;
    if single_line == compact_style {
        return None;
    }
    Some(if compact_style { MSG_COMPACT } else { MSG_EXPANDED })
}

/// Rendered parameter list: parenthesized list trimmed, bare list as-is.
fn arguments_text(params: &[u8]) -> String {
    if params.first() == Some(&b'(') {
        let inner = &params[1..params.len().saturating_sub(1)];
        format!("({})", String::from_utf8_lossy(inner).trim())
    } else {
        format!(" {}", String::from_utf8_lossy(params))
    }
}

fn line_start_indent(source: &SourceFile, node: Node<'_>) -> usize {
    let bytes = source.as_bytes();
    let start = bytes[..node.start_byte()]
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |p| p + 1);
    let mut n = 0;
    while start + n < bytes.len() && (bytes[start + n] == b' ' || bytes[start + n] == b'\t') {
        n += 1;
    }
    n
}

impl Cop for EmptyMethod {
    fn name(&self) -> &'static str {
        "Style/EmptyMethod"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method", "singleton_method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if !empty_body(node) {
            return;
        }
        let text = node_bytes(source, node);
        if contains_comment(&String::from_utf8_lossy(text)) {
            return;
        }
        let compact_style = config.get_str("EnforcedStyle", "compact") == "compact";
        let Some(msg) = style_msg(node, compact_style) else {
            return;
        };
        report(
            self,
            source,
            node,
            text.len(),
            msg,
            compact_style,
            corrections,
            diagnostics,
        );
    }
}

/// Diagnostic + compact/expanded replacement for a flagged empty method.
fn report(
    cop: &EmptyMethod,
    source: &SourceFile,
    node: Node<'_>,
    highlight_length: usize,
    msg: &str,
    compact_style: bool,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg.to_string());
    diag.highlight_length = highlight_length;
    if push_replace(
        &mut corrections,
        node.start_byte(),
        node.end_byte(),
        corrected(source, node, compact_style),
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyMethod, "cops/style/empty_method");

    fn config(style: &str) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("EnforcedStyle".into(), serde_yml::Value::from(style));
        cfg
    }

    #[test]
    fn expanded_style_offense() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &EmptyMethod,
            b"def foo; end\n^^^^^^^^^^^^^ Style/EmptyMethod: Put the `end` of empty method definitions on the next line.\ndef self.foo; end\n^^^^^^^^^^^^^^^^^ Style/EmptyMethod: Put the `end` of empty method definitions on the next line.\n",
            config("expanded"),
        );
    }

    #[test]
    fn expanded_style_no_offense() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &EmptyMethod,
            b"def foo\nend\ndef self.foo\nend\n",
            config("expanded"),
        );
    }
}
