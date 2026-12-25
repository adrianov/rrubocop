//! Style/BitwisePredicate — prefer `anybits?` / `allbits?` / `nobits?` over
//! direct comparisons on `(x & flags)`.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct BitwisePredicate;

impl Cop for BitwisePredicate {
    fn name(&self) -> &'static str {
        "Style/BitwisePredicate"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "binary"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"positive?", b"zero?"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(preferred) = preferred_method(source, node) else {
            return;
        };
        let Some(bit_op) = inner_bit_operation(source, node) else {
            return;
        };
        let (Some(lhs), Some(rhs)) = (operand(&bit_op, 0), operand(&bit_op, 1)) else {
            return;
        };
        let preferred_text = format!(
            "{}.{}({})",
            node_text(source, lhs),
            preferred,
            node_text(source, rhs)
        );
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            format!("Replace with `{preferred_text}` for comparison with bit flags."),
        ));
    }
}

/// The `&` operation wrapped in parentheses (receiver / LHS of the comparison).
fn inner_bit_operation<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let recv = comparison_receiver(node)?;
    if recv.kind() != "parenthesized_statements" {
        return None;
    }
    bit_and_inside(source, recv)
}

/// Receiver / LHS of the comparison, by node kind.
fn comparison_receiver<'a>(node: Node<'a>) -> Option<Node<'a>> {
    match node.kind() {
        "binary" => node.child_by_field_name("left"),
        _ => node.child_by_field_name("receiver"),
    }
}

fn bit_and_inside<'a>(source: &SourceFile, recv: Node<'a>) -> Option<Node<'a>> {
    let mut cur = recv.walk();
    recv.children(&mut cur)
        .find(|c| c.is_named() && c.kind() == "binary")
        .filter(|b| anon_operator(source, *b).as_deref() == Some(&b"&"[..]))
}

fn operand<'a>(node: &Node<'a>, idx: usize) -> Option<Node<'a>> {
    match idx {
        0 => node.child_by_field_name("left"),
        _ => node.child_by_field_name("right"),
    }
}

fn preferred_method(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    if node.kind() == "binary" {
        binary_method(source, node)
    } else {
        predicate_method(source, node)
    }
}

fn binary_method(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    let rhs = node.child_by_field_name("right")?;
    match anon_operator(source, node)?.as_slice() {
        b">" | b"!=" => int_is(rhs, source, "0").then_some("anybits?"),
        b">=" => int_is(rhs, source, "1").then_some("anybits?"),
        b"==" => eq_rhs(source, node, rhs),
        _ => None,
    }
}

fn predicate_method(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    match crate::cop::shared::call_method_name(source, node)? {
        b"positive?" => Some("anybits?"),
        b"zero?" => Some("nobits?"),
        _ => None,
    }
}

fn anon_operator(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c).to_vec())
}

fn eq_rhs(source: &SourceFile, node: Node<'_>, rhs: Node<'_>) -> Option<&'static str> {
    if int_is(rhs, source, "0") {
        return Some("nobits?");
    }
    // allbits?: (x & flags) == flags — RHS matches either operand of the `&`.
    let bit_op = inner_bit_operation(source, node)?;
    let left = operand(&bit_op, 0)?;
    let right = operand(&bit_op, 1)?;
    [left, right]
        .iter()
        .any(|f| node_bytes(source, *f) == node_bytes(source, rhs))
        .then_some("allbits?")
}

fn int_is(node: Node<'_>, source: &SourceFile, value: &str) -> bool {
    node.kind() == "integer" && node_bytes(source, node) == value.as_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(BitwisePredicate, "cops/style/bitwise_predicate");
}
