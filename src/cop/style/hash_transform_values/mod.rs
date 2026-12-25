//! Style/HashTransformValues — value-transforming pipelines → `transform_values`.

mod matchers;
mod shapes;

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use matchers::{bytes_of, contains_lvar_named, Captures};
use shapes::{from_each_with_object, from_hash_brackets, from_map_block, from_to_h};

pub struct HashTransformValues;

const NEW_METHOD: &str = "transform_values";

fn handle(
    cop: &HashTransformValues,
    source: &SourceFile,
    node: Node<'_>,
    captures: Captures<'_>,
    desc: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // If value didn't actually change either, likely not a hash — skip.
    if captures.transforming.kind() == "identifier"
        && bytes_of(source, captures.transforming) == captures.transformed.as_bytes()
    {
        return;
    }
    // Value transformation must not use the key.
    if contains_lvar_named(source, captures.transforming, bytes_of(source, captures.unchanged)) {
        return;
    }
    // Value transformation must use the value.
    if !contains_lvar_named(source, captures.transforming, captures.transformed.as_bytes()) {
        return;
    }
    let message = format!("Prefer `{NEW_METHOD}` over `{desc}`.");
    let (line, col) = source.offset_to_line_col(node.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, message));
}

impl Cop for HashTransformValues {
    fn name(&self) -> &'static str {
        "Style/HashTransformValues"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["element_reference", "call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to_h", b"each_with_object"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        // Reference minimum_target_ruby_version 2.5; to_h{...} needs 2.6.
        let ruby = config.get_f64("TargetRubyVersion", 4.0);
        if ruby < 2.5 {
            return;
        }
        match node.kind() {
            "element_reference" => {
                if let Some((captures, desc)) = from_hash_brackets(source, node) {
                    handle(self, source, node, captures, &desc, diagnostics);
                }
            }
            "call" | "command" | "command_call" => {
                check_call(self, source, node, ruby, diagnostics);
            }
            _ => {}
        }
    }
}

/// each_with_object / to_h{...} / map{...}.to_h pipeline forms.
fn check_call(
    cop: &HashTransformValues,
    source: &SourceFile,
    node: Node<'_>,
    ruby: f64,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if call_method_name(source, node) == Some(b"each_with_object") {
        handle_ewo(cop, source, node, diagnostics);
        return;
    }
    if call_method_name(source, node) != Some(b"to_h") {
        return;
    }
    handle_to_h(cop, source, node, ruby, diagnostics);
}

fn handle_ewo(
    cop: &HashTransformValues,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if let Some(block) = node.child_by_field_name("block") {
        if let Some((captures, desc)) = from_each_with_object(source, block) {
            handle(cop, source, node, captures, &desc, diagnostics);
        }
    }
}

/// `{a: 1}.to_h { ... }` or `{a: 1}.map { ... }.to_h`.
fn handle_to_h(
    cop: &HashTransformValues,
    source: &SourceFile,
    node: Node<'_>,
    ruby: f64,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // `{a: 1}.to_h { |k, v| [k.to_s, v] }`
    if ruby >= 2.6 {
        if let Some(block) = node.child_by_field_name("block") {
            if let Some((captures, desc)) = from_to_h(source, block) {
                handle(cop, source, node, captures, &desc, diagnostics);
                return;
            }
        }
    }
    // `{a: 1}.map { |k, v| [k.to_s, v] }.to_h`
    if let Some(recv) = call_receiver(node) {
        if let Some(block) = recv.child_by_field_name("block") {
            if let Some((captures, desc)) = from_map_block(source, block) {
                handle(cop, source, node, captures, &desc, diagnostics);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HashTransformValues, "cops/style/hash_transform_values");
}
