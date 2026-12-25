//! Lint/SharedMutableDefault — `Hash.new([])` shares the default value.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/shared_mutable_default.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, is_const_named, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/SharedMutableDefault.
pub struct SharedMutableDefault;

const MSG: &str = "Do not create a Hash with a mutable default value as the default value can accidentally be changed.";

/// `Array.new` / `Hash.new` constructor call (no arguments).
fn bare_ctor_new(source: &SourceFile, node: Node<'_>) -> bool {
    if !argument_nodes(node).is_empty() || call_method_name(source, node) != Some(b"new") {
        return false;
    }
    let Some(recv) = call_receiver(node) else {
        return false;
    };
    is_const_named(source, recv, b"Array") || is_const_named(source, recv, b"Hash")
}

fn lone_capacity_pair(source: &SourceFile, hash: Node<'_>) -> bool {
    let mut cur = hash.walk();
    let pairs: Vec<Node<'_>> = hash
        .named_children(&mut cur)
        .filter(|c| c.kind() == "pair")
        .collect();
    if pairs.len() != 1 {
        return false;
    }
    let Some(key) = pairs[0].child_by_field_name("key") else {
        return false;
    };
    key.kind() == "hash_key_symbol" && node_bytes(source, key) == b"capacity"
}

fn mutable_literal(source: &SourceFile, arg: Node<'_>) -> bool {
    match arg.kind() {
        "array" | "hash" => true,
        "call" => bare_ctor_new(source, arg),
        _ => false,
    }
}

fn hash_new_with_mutable_default(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(recv) = call_receiver(node) else {
        return false;
    };
    if !is_const_named(source, recv, b"Hash") || call_method_name(source, node) != Some(b"new") {
        return false;
    }
    mutable_args_shape(source, &argument_nodes(node))
}

fn mutable_args_shape(source: &SourceFile, args: &[Node<'_>]) -> bool {
    match args {
        [only] => {
            mutable_literal(source, *only)
                && !(only.kind() == "hash" && lone_capacity_pair(source, *only))
        }
        [first, second] => {
            mutable_literal(source, *first)
                && second.kind() == "hash"
                && lone_capacity_pair(source, *second)
        }
        _ => false,
    }
}

impl Cop for SharedMutableDefault {
    fn name(&self) -> &'static str {
        "Lint/SharedMutableDefault"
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
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        if !hash_new_with_mutable_default(source, node) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
    }
}

use crate::correction::Correction;

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SharedMutableDefault, "cops/lint/shared_mutable_default");
}
