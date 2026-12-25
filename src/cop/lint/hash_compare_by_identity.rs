//! Lint/HashCompareByIdentity — `object_id` used as hash key.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/hash_compare_by_identity.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/HashCompareByIdentity.
pub struct HashCompareByIdentity;

const MSG: &str = "Use `Hash#compare_by_identity` instead of using `object_id` for keys.";

fn object_id_call(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "call" && call_method_name(source, node) == Some(b"object_id")
}

impl Cop for HashCompareByIdentity {
    fn name(&self) -> &'static str {
        "Lint/HashCompareByIdentity"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn safe_autocorrect(&self) -> bool {
        false // Safe: false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "element_reference"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"key?", b"has_key?", b"fetch", b"[]", b"[]="]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !identity_keyed(source, node) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
    }
}

fn identity_keyed(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "call" => argument_nodes(node)
            .first()
            .is_some_and(|a| object_id_call(source, *a)),
        "element_reference" => element_reference_keyed(source, node),
        _ => false,
    }
}

fn element_reference_keyed(source: &SourceFile, node: Node<'_>) -> bool {
    let recv = node.child_by_field_name("object");
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .find(|c| Some(c.id()) != recv.map(|r| r.id()))
        .is_some_and(|c| object_id_call(source, c))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HashCompareByIdentity, "cops/lint/hash_compare_by_identity");
}
