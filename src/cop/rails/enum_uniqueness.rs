//! Rails/EnumUniqueness — duplicate values in `enum` declarations.

use std::collections::HashSet;

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, named_kids, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EnumUniqueness;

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

fn value_nodes<'a>(args: Node<'a>) -> Vec<Node<'a>> {
    match args.kind() {
        "array" => named_kids(args),
        "hash" => named_kids(args)
            .into_iter()
            .filter_map(|pair| {
                (pair.kind() == "pair").then(|| {
                    pair.child_by_field_name("value")
                        .or_else(|| pair.named_child(1))
                })?
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn push_dup(
    cop: &EnumUniqueness,
    source: &SourceFile,
    key: Node<'_>,
    item: Node<'_>,
    text: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(item.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!(
            "Duplicate value `{text}` found in `{}` enum declaration.",
            enum_name(source, key)
        ),
    );
    diag.highlight_length = item.end_byte().saturating_sub(item.start_byte()).max(1);
    diagnostics.push(diag);
}

fn report_dups(
    cop: &EnumUniqueness,
    source: &SourceFile,
    key: Node<'_>,
    args: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut seen = HashSet::new();
    for item in value_nodes(args) {
        let text = node_text(source, item);
        if !seen.insert(text.clone()) {
            push_dup(cop, source, key, item, &text, diagnostics);
        }
    }
}

fn pair_enum_value(pair: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    if pair.kind() != "pair" {
        return None;
    }
    let key = pair.child_by_field_name("key").or_else(|| pair.named_child(0))?;
    let val = pair
        .child_by_field_name("value")
        .or_else(|| pair.named_child(1))?;
    matches!(val.kind(), "array" | "hash").then_some((key, val))
}

fn check_old_args(
    cop: &EnumUniqueness,
    source: &SourceFile,
    args: &[Node<'_>],
    diagnostics: &mut Vec<Diagnostic>,
) {
    for arg in args {
        let pairs: Vec<Node<'_>> = if arg.kind() == "pair" {
            vec![*arg]
        } else if arg.kind() == "hash" {
            named_kids(*arg)
        } else {
            continue;
        };
        for pair in pairs {
            if let Some((key, val)) = pair_enum_value(pair) {
                report_dups(cop, source, key, val, diagnostics);
            }
        }
    }
}

fn check_enum(
    cop: &EnumUniqueness,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let args = argument_nodes(node);
    // New: enum :name, {..} / enum :name, [...]
    if args.len() >= 2 && matches!(args[1].kind(), "array" | "hash") {
        report_dups(cop, source, args[0], args[1], diagnostics);
    }
    check_old_args(cop, source, &args, diagnostics);
}

impl Cop for EnumUniqueness {
    fn name(&self) -> &'static str {
        "Rails/EnumUniqueness"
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
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if call_method_name(source, node) != Some(b"enum") || call_receiver(node).is_some() {
            return;
        }
        check_enum(self, source, node, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EnumUniqueness, "cops/rails/enum_uniqueness");
}
