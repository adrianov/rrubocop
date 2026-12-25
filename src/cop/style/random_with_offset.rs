//! Style/RandomWithOffset — `rand(6) + 1` → `rand(1..6)`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, is_const_named, named_kids, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod shapes;

use shapes::{modified_shape, offset_shape};

pub struct RandomWithOffset;

const MSG: &str = "Prefer ranges when generating random numbers instead of integers with offsets.";

impl Cop for RandomWithOffset {
    fn name(&self) -> &'static str {
        "Style/RandomWithOffset"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary", "call", "csend"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"succ", b"pred", b"next"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let shape = match node.kind() {
            "binary" => offset_shape(source, node),
            _ => modified_shape(source, node),
        };
        let Some(shape) = shape else {
            return;
        };
        let msg = MSG.to_string();
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        if let Some(corr) = corrections.as_deref_mut() {
            corr.push(Correction {
                start: node.start_byte(),
                end: node.end_byte(),
                replacement: format!("{}({}..{})", shape.prefix, shape.lo, shape.hi),
                cop_name: self.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

/// `nil` / `Random` / `Kernel` receiver (optionally `::`-prefixed constants).
fn rand_receiver_ok(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "constant" | "scope_resolution" => {
            is_const_named(source, node, b"Random") || is_const_named(source, node, b"Kernel")
        }
        _ => false,
    }
}

fn parse_int(bytes: &[u8]) -> Option<i128> {
    std::str::from_utf8(bytes).ok()?.parse().ok()
}

fn int_value(source: &SourceFile, node: Node<'_>) -> Option<i128> {
    match node.kind() {
        "integer" => parse_int(node_bytes(source, node)),
        // `-N` folds into a negative integer for RuboCop's parser
        "unary" => {
            let op = node_bytes(source, node.child_by_field_name("operator")?);
            if op != b"-" {
                return None;
            }
            let operand = node.child_by_field_name("operand")?;
            parse_int(node_bytes(source, operand))
        }
        _ => None,
    }
}

/// A `rand(6)` / `rand(1..5)` call (also `Random.rand(...)`, `Kernel.rand(...)`).
fn rand_call(source: &SourceFile, node: Node<'_>) -> bool {
    if !matches!(node.kind(), "call" | "command") || call_method_name(source, node) != Some(b"rand")
    {
        return false;
    }
    let recv_ok = call_receiver(node).is_none_or(|r| rand_receiver_ok(source, r));
    recv_ok && argument_list(node).is_some_and(|a| !a.is_empty())
}

fn argument_list(node: Node<'_>) -> Option<Vec<Node<'_>>> {
    let args = node.child_by_field_name("arguments")?;
    Some(named_kids(args))
}

fn range_bounds(source: &SourceFile, node: Node<'_>) -> Option<(i128, i128, bool)> {
    if node.kind() != "range" {
        return None;
    }
    let begin = int_value(source, node.child_by_field_name("begin")?)?;
    let end = int_value(source, node.child_by_field_name("end")?)?;
    let exclusive = node_bytes(source, node.child_by_field_name("operator")?) == b"...";
    Some((begin, end, exclusive))
}

/// Boundaries `(lo, hi)` of the random span: `rand(n)` → `(0, n-1)`,
/// `rand(a..b)` → `(a, b)`, `rand(a...b)` → `(a, b-1)`.
fn rand_arg_bounds(source: &SourceFile, node: Node<'_>) -> Option<(i128, i128)> {
    let args = argument_list(node)?;
    match args.as_slice() {
        [only] => match only.kind() {
            "integer" | "unary" => {
                let v = int_value(source, *only)?;
                Some((0, v - 1))
            }
            "range" => {
                let (lo, hi, exclusive) = range_bounds(source, *only)?;
                Some((lo, if exclusive { hi - 1 } else { hi }))
            }
            _ => None,
        },
        _ => None,
    }
}

fn rand_prefix(source: &SourceFile, rand: Node<'_>) -> String {
    match call_receiver(rand) {
        Some(r) if rand_receiver_ok(source, r) => {
            format!(
                "{}.rand",
                String::from_utf8_lossy(&source.as_bytes()[r.start_byte()..r.end_byte()])
            )
        }
        _ => "rand".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RandomWithOffset, "cops/style/random_with_offset");
}
