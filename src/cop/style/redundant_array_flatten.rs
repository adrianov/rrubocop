//! Style/RedundantArrayFlatten — `x.flatten.join` → `x.join`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantArrayFlatten;

const MSG: &str = "Remove the redundant `flatten`.";

fn is_nil_literal(node: Node<'_>) -> bool {
    node.kind() == "nil"
}

/// Verified against rubocop 1.77: only a receiverless `flatten` misses the
/// pattern — any explicit receiver (even the `nil` literal) is matched.
fn flatten_has_receiver(node: Node<'_>) -> bool {
    call_receiver(node).is_some()
}

/// Parent call: `(... .flatten).join` with no argument or a literal `nil`.
fn redundant_flatten_join(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if call_method_name(source, parent) != Some(b"join") {
        return false;
    }
    if call_receiver(parent).is_none_or(|r| r.id() != node.id()) {
        return false;
    }
    let args = argument_nodes(parent);
    match args.as_slice() {
        [] => true,
        [only] => is_nil_literal(*only),
        _ => false,
    }
}

/// Offense starts at the flatten call's dot (`.` / `&.`), like RuboCop's
/// `node.loc.dot.begin.join(node.source_range.end)`.
fn offense_span(node: Node<'_>) -> (usize, usize) {
    let dot = node
        .child_by_field_name("operator")
        .map(|op| op.start_byte())
        .unwrap_or_else(|| {
            crate::cop::shared::method_node(node)
                .map(|m| m.start_byte())
                .unwrap_or(node.start_byte())
        });
    (dot, node.end_byte())
}


impl Cop for RedundantArrayFlatten {
    fn name(&self) -> &'static str {
        "Style/RedundantArrayFlatten"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "csend"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"flatten"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !flatten_has_receiver(node) || !redundant_flatten_join(source, node) {
            return;
        }
        let (start, end) = offense_span(node);
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if let Some(corr) = corrections.as_mut() {
            corr.push(Correction {
                start,
                end,
                replacement: String::new(),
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
    crate::cop_fixture_tests!(RedundantArrayFlatten, "cops/style/redundant_array_flatten");
}
