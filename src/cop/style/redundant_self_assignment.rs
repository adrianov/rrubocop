//! Style/RedundantSelfAssignment — `x = x.concat(y)` / `self.a = self.a.push(b)`.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_self_assignment.rb

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantSelfAssignment;

const METHODS_RETURNING_SELF: &[&[u8]] = &[
    b"append", b"clear", b"collect!", b"compare_by_identity", b"concat", b"delete_if",
    b"fill", b"initialize_copy", b"insert", b"keep_if", b"map!", b"merge!", b"prepend",
    b"push", b"rehash", b"replace", b"reverse!", b"rotate!", b"shuffle!", b"sort!",
    b"sort_by!", b"transform_keys!", b"transform_values!", b"unshift", b"update",
];

fn msg(method: &[u8]) -> String {
    format!(
        "Redundant self assignment detected. Method `{}` modifies its receiver in place.",
        String::from_utf8_lossy(method)
    )
}

/// Assignment where the left side is a variable (`x`, `@x`, `@@x`, `$x`).
fn var_assign_left<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let left = node.child_by_field_name("left")?;
    match left.kind() {
        "identifier" | "instance_variable" | "class_variable" | "global_variable" => {
            Some(node_bytes(source, left))
        }
        _ => None,
    }
}

/// `x = x.concat(y)`: RHS is a call on the same variable using an in-place method.
fn local_var_form<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(&'a [u8], Node<'a>, Node<'a>)> {
    let name = var_assign_left(source, node)?;
    let rhs = node.child_by_field_name("right")?;
    if !matches!(rhs.kind(), "call" | "command" | "command_call") {
        return None;
    }
    let method = call_method_name(source, rhs)?;
    if !METHODS_RETURNING_SELF.contains(&method) {
        return None;
    }
    let receiver = call_receiver(rhs)?;
    if receiver.kind() != "identifier" || node_bytes(source, receiver) != name {
        return None;
    }
    Some((method, rhs, receiver))
}

/// `a.b = a.b.concat(x)` (or `self.a = ...`): LHS is a setter-style `call`.
fn setter_form<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(&'a [u8], Node<'a>, Node<'a>)> {
    let left = node.child_by_field_name("left")?;
    if left.kind() != "call" {
        return None;
    }
    let lhs_method = call_method_name(source, left)?;
    let lhs_receiver = call_receiver(left)?;
    let rhs = node.child_by_field_name("right")?;
    let (method, receiver) = in_place_call(source, rhs)?;
    if !same_target(source, left, lhs_method, receiver) {
        return None;
    }
    Some((method, rhs, lhs_receiver))
}

/// RHS must be an in-place mutator invoked on a receiver.
fn in_place_call<'a>(source: &'a SourceFile, rhs: Node<'a>) -> Option<(&'a [u8], Node<'a>)> {
    if !matches!(rhs.kind(), "call" | "command" | "command_call") {
        return None;
    }
    let method = call_method_name(source, rhs)?;
    if !METHODS_RETURNING_SELF.contains(&method) {
        return None;
    }
    let receiver = call_receiver(rhs)?;
    if receiver.kind() != "call" {
        return None;
    }
    Some((method, receiver))
}

/// RHS receiver reads the same value the setter target holds.
fn same_target(
    source: &SourceFile,
    left: Node<'_>,
    lhs_method: &[u8],
    receiver: Node<'_>,
) -> bool {
    call_method_name(source, receiver) == Some(lhs_method)
        && node_bytes(source, receiver) == node_bytes(source, left)
}

fn eq_operator(node: Node<'_>) -> Option<(usize, usize)> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named() && c.kind() == "=")
        .map(|op| (op.start_byte(), op.end_byte()))
}

impl RedundantSelfAssignment {
    /// Local-var form is replaced whole; setter form keeps only the call.
    fn correct(
        &self,
        mut corrections: Option<&mut Vec<Correction>>,
        source: &SourceFile,
        node: Node<'_>,
        rhs: Node<'_>,
    ) -> bool {
        if local_var_form(source, node).is_some() {
            let replacement = String::from_utf8_lossy(node_bytes(source, rhs)).into_owned();
            push_replace(
                &mut corrections,
                node.start_byte(),
                node.end_byte(),
                replacement,
                self.name(),
            )
        } else {
            // Remove `receiver.method = ` — keep only the in-place call.
            push_replace(&mut corrections, node.start_byte(), rhs.start_byte(), "", self.name())
        }
    }

    fn form<'a>(
        &self,
        source: &'a SourceFile,
        node: Node<'a>,
    ) -> Option<(&'a [u8], Node<'a>, Node<'a>)> {
        local_var_form(source, node).or_else(|| setter_form(source, node))
    }
}

impl Cop for RedundantSelfAssignment {
    fn name(&self) -> &'static str {
        "Style/RedundantSelfAssignment"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((method, rhs, _)) = self.form(source, node) else {
            return;
        };
        let Some((op_start, op_end)) = eq_operator(node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(op_start);
        let mut diag = self.diagnostic(source, line, col, msg(method));
        diag.highlight_length = op_end - op_start;
        if self.correct(corrections, source, node, rhs) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantSelfAssignment, "cops/style/redundant_self_assignment");
}
