//! Rails/StripHeredoc — enforce squiggly heredoc over `.strip_heredoc`.
//!
//! Reference: rubocop-rails 2.32.0 Rails/StripHeredoc.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct StripHeredoc;

const MSG: &str = "Use squiggly heredoc (`<<~`) instead of `strip_heredoc`.";

/// `heredoc.source.sub(/\A<<(-|~)?/, '<<~')`
fn squiggly(opener: &[u8]) -> Vec<u8> {
    let mut out = b"<<~".to_vec();
    if opener.starts_with(b"<<-") || opener.starts_with(b"<<~") {
        out.extend_from_slice(&opener[3..]);
    } else {
        out.extend_from_slice(&opener[2..]);
    }
    out
}

/// Replace the heredoc opener with its squiggly form.
fn push_opener_edit(source: &SourceFile, receiver: Node<'_>, hit: &mut Hit) {
    let opener = node_bytes(source, receiver);
    let text = String::from_utf8_lossy(&squiggly(opener)).into_owned();
    hit.edits.push((receiver.start_byte(), receiver.end_byte(), text));
}

/// Drop the `.`/`&.` separators and the trailing method name.
fn push_call_edits(source: &SourceFile, node: Node<'_>, hit: &mut Hit) {
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        let bytes = node_bytes(source, child);
        if child.is_named() {
            continue;
        }
        if bytes == b"." || bytes == b"&." {
            hit.edits
                .push((child.start_byte(), child.end_byte(), String::new()));
        }
    }
    if let Some(method) = node.child_by_field_name("method") {
        hit.edits
            .push((method.start_byte(), method.end_byte(), String::new()));
    }
}

fn check_call(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(receiver) = call_receiver(node).filter(|r| r.kind() == "heredoc_beginning") else {
        return;
    };
    let mut hit = Hit::new(node.start_byte(), node.end_byte(), MSG.to_string());
    push_opener_edit(source, receiver, &mut hit);
    push_call_edits(source, node, &mut hit);
    emit_opt(cop, source, Some(hit), diagnostics, corrections);
}

impl Cop for StripHeredoc {
    fn name(&self) -> &'static str {
        "Rails/StripHeredoc"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"strip_heredoc"]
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
    crate::cop_fixture_tests!(StripHeredoc, "cops/rails/strip_heredoc");
}
