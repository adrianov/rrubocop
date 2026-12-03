//! Rails/EnumHash — prefer hash over array in `enum` declarations.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, named_kids, node_bytes, node_text,
    push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EnumHash;

fn rails_ok(config: &CopConfig) -> bool {
    // New `enum :name, [...]` form is Rails 7+; old hash form always checked.
    config.get_f64("TargetRailsVersion", 7.0) >= 7.0
}

fn enum_name(source: &SourceFile, key: Node<'_>) -> String {
    match key.kind() {
        "simple_symbol" => node_text(source, key).trim_start_matches(':').to_string(),
        "string" => {
            let mut cur = key.walk();
            key.named_children(&mut cur)
                .find(|n| n.kind() == "string_content")
                .map(|c| node_text(source, c))
                .unwrap_or_else(|| node_text(source, key))
        }
        "hash_key_symbol" => node_text(source, key),
        _ => node_text(source, key),
    }
}

fn elem_source(source: &SourceFile, elem: Node<'_>) -> String {
    match elem.kind() {
        "simple_symbol" => node_text(source, elem),
        "string" => node_text(source, elem),
        _ => node_text(source, elem),
    }
}

fn build_hash(source: &SourceFile, array: Node<'_>) -> String {
    let parts: Vec<_> = named_kids(array)
        .into_iter()
        .enumerate()
        .map(|(i, elem)| format!("{} => {}", elem_source(source, elem), i))
        .collect();
    format!("{{{}}}", parts.join(", "))
}

fn report_array(
    cop: &EnumHash,
    source: &SourceFile,
    key: Node<'_>,
    array: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(array.start_byte());
    let msg = format!(
        "Enum defined as an array found in `{}` enum declaration. Use hash syntax instead.",
        enum_name(source, key)
    );
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = array.end_byte().saturating_sub(array.start_byte()).max(1);
    if push_replace(
        corrections,
        array.start_byte(),
        array.end_byte(),
        build_hash(source, array),
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn check_pair(
    cop: &EnumHash,
    source: &SourceFile,
    pair: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if pair.kind() != "pair" {
        return;
    }
    let key = pair.child_by_field_name("key").or_else(|| pair.named_child(0));
    let val = pair.child_by_field_name("value").or_else(|| pair.named_child(1));
    let (Some(key), Some(val)) = (key, val) else {
        return;
    };
    if val.kind() == "array" {
        report_array(cop, source, key, val, diagnostics, corrections);
    }
}

fn check_old_syntax(
    cop: &EnumHash,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    for arg in argument_nodes(node) {
        // tree-sitter: `enum status: [...]` is a bare pair arg; also allow wrapped hash.
        if arg.kind() == "pair" {
            check_pair(cop, source, arg, diagnostics, corrections);
        } else if arg.kind() == "hash" {
            for pair in named_kids(arg) {
                check_pair(cop, source, pair, diagnostics, corrections);
            }
        }
    }
}

fn check_new_syntax(
    cop: &EnumHash,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let args = argument_nodes(node);
    if args.len() < 2 || args[1].kind() != "array" {
        return;
    }
    report_array(cop, source, args[0], args[1], diagnostics, corrections);
}

impl Cop for EnumHash {
    fn name(&self) -> &'static str {
        "Rails/EnumHash"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"enum"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if call_method_name(source, node) != Some(b"enum") || call_receiver(node).is_some() {
            return;
        }
        let _ = node_bytes(source, node);
        if rails_ok(config) {
            check_new_syntax(self, source, node, diagnostics, &mut corrections);
        }
        check_old_syntax(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EnumHash, "cops/rails/enum_hash");
}
