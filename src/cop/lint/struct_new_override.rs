//! Lint/StructNewOverride — members overriding `Struct` built-in methods.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/struct_new_override.rb
//! (`STRUCT_METHOD_NAMES` vendored from the reference's runtime list, as
//! upstream itself vendored it in later versions.)

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, is_const_named, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/StructNewOverride.
pub struct StructNewOverride;

const MSG: &str = "`%s` member overrides `Struct#%s` and it may be unexpected.";

/// `Struct.instance_methods` (vendored; see rubocop 1.89 `struct_new_override.rb`).
const STRUCT_METHOD_NAMES: &[&str] = &[
    "!", "!=", "!~", "<=>", "==", "===", "[]", "[]=", "__id__", "__send__", "all?", "any?",
    "chain", "chunk", "chunk_while", "class", "clone", "collect", "collect_concat", "compact",
    "count", "cycle", "deconstruct", "deconstruct_keys", "define_singleton_method", "detect",
    "dig", "display", "drop", "drop_while", "dup", "each", "each_cons", "each_entry",
    "each_pair", "each_slice", "each_with_index", "each_with_object", "entries", "enum_for",
    "eql?", "equal?", "extend", "filter", "filter_map", "find", "find_all", "find_index",
    "first", "flat_map", "freeze", "frozen?", "grep", "grep_v", "group_by", "hash", "include?",
    "inject", "inspect", "instance_eval", "instance_exec", "instance_of?",
    "instance_variable_defined?", "instance_variable_get", "instance_variable_set",
    "instance_variables", "is_a?", "itself", "kind_of?", "lazy", "length", "map", "max",
    "max_by", "member?", "members", "method", "methods", "min", "min_by", "minmax",
    "minmax_by", "nil?", "none?", "object_id", "one?", "partition", "private_methods",
    "protected_methods", "public_method", "public_methods", "public_send", "reduce", "reject",
    "remove_instance_variable", "respond_to?", "reverse_each", "select", "send",
    "singleton_class", "singleton_method", "singleton_methods", "size", "slice_after",
    "slice_before", "slice_when", "sort", "sort_by", "sum", "take", "take_while", "tally",
    "tap", "then", "to_a", "to_enum", "to_h", "to_s", "to_set", "uniq", "values", "values_at",
    "yield_self", "zip",
];

fn member_value(source: &SourceFile, arg: Node<'_>) -> Option<String> {
    match arg.kind() {
        "simple_symbol" => Some(
            String::from_utf8_lossy(&node_bytes(source, arg)[1..]).into_owned(),
        ),
        "delimited_symbol" | "string" => {
            let mut cur = arg.walk();
            let value: Vec<u8> = arg
                .named_children(&mut cur)
                .filter(|c| c.kind() == "string_content")
                .flat_map(|c| node_bytes(source, c).to_vec())
                .collect();
            Some(String::from_utf8_lossy(&value).into_owned())
        }
        _ => None,
    }
}

fn member_inspect(value: &str, quoted: bool) -> String {
    if quoted {
        format!(":{value}")
    } else {
        format!("\"{value}\"")
    }
}

impl Cop for StructNewOverride {
    fn name(&self) -> &'static str {
        "Lint/StructNewOverride"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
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
        let Some(recv) = call_receiver(node) else {
            return;
        };
        if !is_const_named(source, recv, b"Struct") || call_method_name(source, node) != Some(b"new")
        {
            return;
        }
        for (index, arg) in argument_nodes(node).iter().enumerate() {
            check_member(self, source, index, *arg, diagnostics);
        }
    }
}

fn check_member(
    cop: &StructNewOverride,
    source: &SourceFile,
    index: usize,
    arg: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // Ignore if the first argument is a class name.
    if index == 0 && arg.kind() == "string" {
        return;
    }
    let quoted = arg.kind() != "string";
    let Some(value) = member_value(source, arg) else {
        return;
    };
    if !STRUCT_METHOD_NAMES.contains(&value.as_str()) {
        return;
    }
    let message = MSG
        .replacen("%s", &member_inspect(&value, quoted), 1)
        .replacen("%s", &value, 1);
    let (line, col) = source.offset_to_line_col(arg.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, message));
}

use crate::correction::Correction;

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(StructNewOverride, "cops/lint/struct_new_override");
}
