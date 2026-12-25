//! Lint/SelfAssignment — `x = x`, `h[k] = h[k]`, `obj.attr = obj.attr`, masgn, op-assign.

use tree_sitter::Node;

use crate::cop::shared::{method_node, named_kids, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/SelfAssignment.
pub struct SelfAssignment;

const MSG: &str = "Self-assignment detected.";

impl Cop for SelfAssignment {
    fn name(&self) -> &'static str {
        "Lint/SelfAssignment"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment", "operator_assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        let redundant = match node.kind() {
            "assignment" => simple_or_index_or_attribute(source, node),
            "operator_assignment" => op_assignment(source, node),
            _ => false,
        };
        if !redundant {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
    }
}

fn simple_or_index_or_attribute(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(pair) = assignment_pair(node) else {
        return false;
    };
    let (left, right) = pair;
    if left.kind() == "left_assignment_list" && right.kind() == "right_assignment_list" {
        return multiple_self_assignment(source, left, right);
    }
    identical_nodes(source, left, right) && kind_is_self_assignment(source, left, right)
}

fn assignment_pair(node: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    Some((left, right))
}

fn identical_nodes(source: &SourceFile, left: Node<'_>, right: Node<'_>) -> bool {
    left.kind() == right.kind() && node_bytes(source, left) == node_bytes(source, right)
}

/// Both sides already compared byte-identical; per-kind final check.
fn kind_is_self_assignment(source: &SourceFile, left: Node<'_>, right: Node<'_>) -> bool {
    match left.kind() {
        "identifier" | "constant" | "instance_variable" | "class_variable" | "global_variable" => true,
        // Bare identifier keys may be method calls (`h[foo]`) — not self-assignment.
        "element_reference" => !matches!(key_kind(left), "call" | "identifier"),
        "call" => attribute_self_assignment(source, left, right),
        _ => false,
    }
}

/// `a, b = a, b` — pairwise identical variable self-assignment.
fn multiple_self_assignment(source: &SourceFile, left: Node<'_>, right: Node<'_>) -> bool {
    let lhs = named_kids(left);
    let rhs = named_kids(right);
    lhs.len() == rhs.len()
        && lhs.iter().zip(rhs.iter()).all(|(l, r)| {
            r.kind() == l.kind() && node_bytes(source, *r) == node_bytes(source, *l)
        })
}

fn key_kind(element_ref: Node<'_>) -> &'static str {
    let object = element_ref.child_by_field_name("object");
    named_kids(element_ref)
        .into_iter()
        .filter(|k| Some(*k) != object)
        .map(|k| k.kind())
        .next()
        .unwrap_or("")
}

/// `obj.attr = obj.attr` — receiver matches and RHS is a bare method call.
fn attribute_self_assignment(source: &SourceFile, left: Node<'_>, right: Node<'_>) -> bool {
    let (Some(lr), Some(rr)) = (call_receiver_of(left), call_receiver_of(right)) else {
        return false;
    };
    let (Some(lm), Some(rm)) = (method_node(left), method_node(right)) else {
        return false;
    };
    node_bytes(source, lr) == node_bytes(source, rr)
        && node_bytes(source, lm) == node_bytes(source, rm)
        && named_kids(right).iter().all(|k| !argument_like(k.kind()))
}

fn argument_like(kind: &str) -> bool {
    matches!(kind, "argument_list" | "block" | "do_block" | "block_argument")
}

fn call_receiver_of(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("receiver")
}

/// `x ||= x` / `x &&= x` (plain `+=`-style self-assignment is not flagged).
fn op_assignment(source: &SourceFile, node: Node<'_>) -> bool {
    if !matches!(op_assignment_operator(source, node), Some(b"||=") | Some(b"&&=")) {
        return false;
    }
    let Some(pair) = assignment_pair(node) else {
        return false;
    };
    let (left, right) = pair;
    is_simple_variable(left) && right.kind() == left.kind() && node_bytes(source, left) == node_bytes(source, right)
}

fn op_assignment_operator<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    node.children(&mut node.walk())
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

fn is_simple_variable(left: Node<'_>) -> bool {
    matches!(
        left.kind(),
        "identifier" | "instance_variable" | "class_variable" | "global_variable"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SelfAssignment, "cops/lint/self_assignment");

    #[test]
    fn multiple_assignment() {
        let src = "\
a, b = a, b
^ Lint/SelfAssignment: Self-assignment detected.
";
        crate::testutil::assert_cop_offenses_full(&SelfAssignment, src.as_bytes());
    }

    #[test]
    fn no_offense_variants() {
        let src = b"\
foo = bar
a, b = b, a
Foo = Bar
hash['foo'] = hash['bar']
obj.attr = obj.attr2
h[foo] = h[foo]
foo ||= bar
foo += foo
x = x.to_s
";
        crate::testutil::assert_cop_no_offenses_full(&SelfAssignment, src);
    }
}
