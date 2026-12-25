//! Lint/HashNewWithKeywordArgumentsAsDefault — `Hash.new(k: v)` kwargs trap.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/hash_new_with_keyword_arguments_as_default.rb

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_bytes,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/HashNewWithKeywordArgumentsAsDefault.
pub struct HashNewWithKeywordArgumentsAsDefault;

const MSG: &str = "Use a hash literal instead of keyword arguments.";

fn hash_new_kwargs<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node) != Some(b"new") {
        return None;
    }
    let recv = call_receiver(node)?;
    if !is_const_named(source, recv, b"Hash") {
        return None;
    }
    // Bare keyword pairs in the argument list (`Hash.new(k: v)`), not braces.
    let args = argument_nodes(node);
    if !args.is_empty() && args.iter().all(|a| a.kind() == "pair") {
        return Some(args[0]);
    }
    None
}

fn capacity_default(source: &SourceFile, pair: Node<'_>) -> bool {
    let Some(key) = pair.child_by_field_name("key") else {
        return false;
    };
    node_bytes(source, key) == b"capacity" || node_bytes(source, key) == b":capacity"
}

fn span_of(pairs: &[Node<'_>]) -> (usize, usize) {
    (pairs[0].start_byte(), pairs[pairs.len() - 1].end_byte())
}

impl Cop for HashNewWithKeywordArgumentsAsDefault {
    fn name(&self) -> &'static str {
        "Lint/HashNewWithKeywordArgumentsAsDefault"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false // Enabled: pending
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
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
        let Some(first_pair) = hash_new_kwargs(source, node) else {
            return;
        };
        let pairs = argument_nodes(node);
        if pairs.len() == 1 && capacity_default(source, first_pair) {
            return;
        }
        let (start, end) = span_of(&pairs);
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if let Some(corr) = corrections.as_deref_mut() {
            corr.push(Correction {
                start,
                end,
                replacement: format!(
                    "{{ {} }}",
                    String::from_utf8_lossy(&source.as_bytes()[start..end])
                ),
                cop_name: self.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        HashNewWithKeywordArgumentsAsDefault,
        "cops/lint/hash_new_with_keyword_arguments_as_default"
    );
}
