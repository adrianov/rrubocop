//! Performance/ConstantRegexp — interpolated regexes whose holes are constants.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, named_kids, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{emit_opt, Hit};

pub struct ConstantRegexp;

const MSG: &str =
    "Extract this regexp into a constant, memoize it, or append an `/o` option to its options.";

fn interpolations(node: Node<'_>) -> Vec<Node<'_>> {
    named_kids(node)
        .into_iter()
        .filter(|c| c.kind() == "interpolation")
        .collect()
}

fn const_hole(source: &SourceFile, interp: Node<'_>) -> bool {
    let kids: Vec<_> = named_kids(interp)
        .into_iter()
        .filter(|c| c.kind() != "comment")
        .collect();
    let [inner] = kids.as_slice() else {
        return false;
    };
    matches!(inner.kind(), "constant" | "scope_resolution") || regexp_escape_const(source, *inner)
}

fn regexp_escape_const(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"escape")
        && call_receiver(node)
            .is_some_and(|r| r.kind() == "constant" && node_bytes(source, r) == b"Regexp")
        && matches!(argument_nodes(node).as_slice(), [a] if matches!(a.kind(), "constant" | "scope_resolution"))
}

fn allowed_assignment(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.parent();
    while let Some(anc) = cur {
        if anc.kind() == "assignment" {
            if let Some(left) = anc.child_by_field_name("left") {
                if matches!(left.kind(), "constant" | "scope_resolution") {
                    return true;
                }
            }
        }
        if anc.kind() == "operator_assignment" {
            if anc
                .child_by_field_name("operator")
                .is_some_and(|op| node_bytes(source, op) == b"||=")
            {
                return true;
            }
        }
        cur = anc.parent();
    }
    false
}

fn has_o_flag(source: &SourceFile, node: Node<'_>) -> bool {
    super::regex_meta::regex_flags(node_bytes(source, node)).contains(&b'o')
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    interpolating_const_regexp(source, node)
        .then(|| Hit::node(node, MSG.into()).edit(node.end_byte(), node.end_byte(), "o"))
}

fn interpolating_const_regexp(source: &SourceFile, node: Node<'_>) -> bool {
    if has_o_flag(source, node) || allowed_assignment(source, node) {
        return false;
    }
    let holes = interpolations(node);
    let only_hole = holes.len() == 1 && named_kids(node).len() == 1;
    !holes.is_empty() && !only_hole && holes.iter().all(|h| const_hole(source, *h))
}

impl Cop for ConstantRegexp {
    fn name(&self) -> &'static str {
        "Performance/ConstantRegexp"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["regex"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ConstantRegexp, "cops/performance/constant_regexp");
}
