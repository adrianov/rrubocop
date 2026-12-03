//! Style/ZeroLengthPredicate — `length == 0` → `empty?`.

use tree_sitter::Node;

use crate::cop::shared::{
    call_method_name, call_receiver, is_const_named, node_bytes, node_text, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ZeroLengthPredicate;

fn int_lit(source: &SourceFile, n: Node<'_>, want: &[u8]) -> bool {
    n.kind() == "integer" && node_bytes(source, n) == want
}

fn length_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let m = call_method_name(source, node)?;
    (m == b"length" || m == b"size").then_some(node)
}

fn fileish_recv(source: &SourceFile, recv: Node<'_>) -> bool {
    if !matches!(recv.kind(), "call" | "command" | "command_call") {
        return false;
    }
    let m = call_method_name(source, recv);
    let class = call_receiver(recv);
    match m {
        Some(b"stat") => class.is_some_and(|r| is_const_named(source, r, b"File")),
        Some(b"new" | b"open") => class.is_some_and(|r| {
            is_const_named(source, r, b"File")
                || is_const_named(source, r, b"Tempfile")
                || is_const_named(source, r, b"StringIO")
        }),
        _ => false,
    }
}

fn non_polymorphic(source: &SourceFile, length: Node<'_>) -> bool {
    call_receiver(length).is_some_and(|r| fileish_recv(source, r))
}

fn zero_side(source: &SourceFile, op: &[u8], length_left: bool, other: Node<'_>) -> Option<bool> {
    if length_left {
        match op {
            b"==" if int_lit(source, other, b"0") => Some(true),
            b"<" if int_lit(source, other, b"1") => Some(true),
            b">" | b"!=" if int_lit(source, other, b"0") => Some(false),
            _ => None,
        }
    } else {
        match op {
            b"==" if int_lit(source, other, b"0") => Some(true),
            b">" if int_lit(source, other, b"1") => Some(true),
            b"<" | b"!=" if int_lit(source, other, b"0") => Some(false),
            _ => None,
        }
    }
}

fn binary_op<'a>(source: &'a SourceFile, bin: Node<'_>) -> Option<&'a [u8]> {
    let mut cur = bin.walk();
    bin.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

fn zero_cmp<'a>(source: &'a SourceFile, bin: Node<'a>) -> Option<(bool, Node<'a>)> {
    if bin.kind() != "binary" {
        return None;
    }
    let op = binary_op(source, bin)?;
    let left = bin.child_by_field_name("left")?;
    let right = bin.child_by_field_name("right")?;
    if let Some(len) = length_call(source, left) {
        return Some((zero_side(source, op, true, right)?, len));
    }
    let len = length_call(source, right)?;
    Some((zero_side(source, op, false, left)?, len))
}

fn zero_predicate<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    (call_method_name(source, node) == Some(b"zero?"))
        .then(|| length_call(source, call_receiver(node)?))
        .flatten()
}

fn replacement(source: &SourceFile, length: Node<'_>, zero: bool) -> String {
    let recv = call_receiver(length)
        .map(|r| node_text(source, r))
        .unwrap_or_default();
    let dot = if call_receiver(length).is_some() {
        "."
    } else {
        ""
    };
    if zero {
        format!("{recv}{dot}empty?")
    } else {
        format!("!{recv}{dot}empty?")
    }
}

fn report(
    cop: &ZeroLengthPredicate,
    source: &SourceFile,
    offense: Node<'_>,
    length: Node<'_>,
    zero: bool,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if non_polymorphic(source, length) {
        return;
    }
    let current = node_text(source, offense);
    let msg = if zero {
        format!("Use `empty?` instead of `{current}`.")
    } else {
        format!("Use `!empty?` instead of `{current}`.")
    };
    let (line, col) = source.offset_to_line_col(offense.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg);
    if push_replace(
        corrections,
        offense.start_byte(),
        offense.end_byte(),
        replacement(source, length, zero),
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for ZeroLengthPredicate {
    fn name(&self) -> &'static str {
        "Style/ZeroLengthPredicate"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary", "call", "command", "command_call"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if let Some(len) = zero_predicate(source, node) {
            report(self, source, node, len, true, diagnostics, &mut corrections);
        } else if let Some((zero, len)) = zero_cmp(source, node) {
            report(self, source, node, len, zero, diagnostics, &mut corrections);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ZeroLengthPredicate, "cops/style/zero_length_predicate");
}
