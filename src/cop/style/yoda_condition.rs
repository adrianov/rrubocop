//! Style/YodaCondition — reverse yoda-condition operands per enforced style.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct YodaCondition;

const REVERSE_COMPARISON: [(&[u8], &str); 4] =
    [(b"<", ">"), (b"<=", ">="), (b">", "<"), (b">=", "<=")];

fn comparison_operator<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    if node.kind() != "binary" {
        return None;
    }
    let op = node.child_by_field_name("operator")?;
    let bytes = node_bytes(source, op);
    matches!(bytes, b"==" | b"!=" | b"<" | b">" | b"<=" | b">=").then_some(bytes)
}

fn is_plain_string(_source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "string"
        && node
            .children(&mut node.walk())
            .all(|c| matches!(c.kind(), "string_content" | "escape_sequence" | "\"" | "'"))
}

fn has_interpolation(node: Node<'_>) -> bool {
    let mut found = false;
    crate::cop::shared::for_each_descendant(node, |n| {
        if n.kind() == "interpolation" {
            found = true;
        }
    });
    found
}

fn literal_range(source: &SourceFile, node: Node<'_>) -> bool {
    let begin = node.child_by_field_name("begin");
    let end = node.child_by_field_name("end");
    begin.is_none_or(|b| is_literal(source, b)) && end.is_none_or(|e| is_literal(source, e))
}

fn literal_pair(source: &SourceFile, node: Node<'_>) -> bool {
    let key = node.child_by_field_name("key");
    let value = node.child_by_field_name("value");
    key.is_none_or(|k| is_literal(source, k)) && value.is_none_or(|v| is_literal(source, v))
}

fn all_children_literal(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .filter(|c| c.is_named())
        .all(|c| is_literal(source, c))
}

/// `literal?` — values known at compile time (recursing into literals).
fn is_literal(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "integer" | "float" | "character" | "simple_symbol" | "true" | "false" | "nil" => true,
        "symbol" | "regex" | "big_decimal_literal" => !has_interpolation(node),
        "string" => is_plain_string(source, node),
        "unary" => node
            .child_by_field_name("operand")
            .is_some_and(|operand| is_literal(source, operand)),
        "range" => literal_range(source, node),
        "array" | "hash" => all_children_literal(source, node),
        "pair" => literal_pair(source, node),
        _ => false,
    }
}

fn constant_portion(source: &SourceFile, node: Node<'_>) -> bool {
    is_literal(source, node) || matches!(node.kind(), "constant" | "scope_resolution")
}

fn interpolated_operand(source: &SourceFile, node: Node<'_>) -> bool {
    (node.kind() == "string" && !is_plain_string(source, node))
        || (node.kind() == "regex" && has_interpolation(node))
}

fn file_constant_guard(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(left) = node.child_by_field_name("left") else {
        return false;
    };
    let Some(right) = node.child_by_field_name("right") else {
        return false;
    };
    node_bytes(source, left) == b"__FILE__"
        && right.kind() == "global_variable"
        && matches!(node_bytes(source, right), b"$0" | b"$PROGRAM_NAME")
}

struct Style {
    enforce_yoda: bool,
    equality_only: bool,
}

fn style(config: &CopConfig) -> Style {
    let enforced = config.get_str("EnforcedStyle", "forbid_for_all_comparison_operators");
    Style {
        enforce_yoda: enforced.starts_with("require_for"),
        equality_only: enforced.ends_with("equality_operators_only"),
    }
}

fn skippable(
    source: &SourceFile,
    node: Node<'_>,
    st: &Style,
    op: &[u8],
    left: Node<'_>,
    right: Node<'_>,
) -> bool {
    // `===` is noncommutative and never flagged (reference guard).
    if op == b"===" {
        return true;
    }
    if st.equality_only && op != b"==" && op != b"!=" {
        return true;
    }
    if file_constant_guard(source, node) {
        return true;
    }
    let left_const = constant_portion(source, left);
    let right_const = constant_portion(source, right);
    let desired = if st.enforce_yoda {
        left_const
    } else {
        right_const
    };
    (left_const && right_const)
        || (!left_const && !right_const)
        || interpolated_operand(source, left)
        || desired
}

fn reversed_operator(op: &[u8]) -> String {
    REVERSE_COMPARISON
        .iter()
        .find(|(from, _)| *from == op)
        .map(|(_, to)| *to)
        .map(String::from)
        .unwrap_or_else(|| String::from_utf8_lossy(op).into_owned())
}

fn reversed_correction(
    cop: &YodaCondition,
    source: &SourceFile,
    node: Node<'_>,
    op: &[u8],
    left: Node<'_>,
    right: Node<'_>,
) -> Correction {
    let reversed = |n: Node<'_>| {
        String::from_utf8_lossy(&source.as_bytes()[n.start_byte()..n.end_byte()]).into_owned()
    };
    let rev_op = reversed_operator(op);
    Correction {
        start: node.start_byte(),
        end: node.end_byte(),
        replacement: format!("{} {rev_op} {}", reversed(right), reversed(left)),
        cop_name: cop.name(),
        cop_index: 0,
    }
}

fn reversed_message(source: &SourceFile, node: Node<'_>) -> String {
    let src = String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()])
        .into_owned();
    format!("Reverse the order of the operands `{src}`.")
}

fn yoda_report(
    cop: &YodaCondition,
    source: &SourceFile,
    node: Node<'_>,
    op: &[u8],
    left: Node<'_>,
    right: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let msg = reversed_message(source, node);
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = node.end_byte() - node.start_byte();
    if let Some(corr) = corrections.as_deref_mut() {
        corr.push(reversed_correction(cop, source, node, op, left, right));
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for YodaCondition {
    fn name(&self) -> &'static str {
        "Style/YodaCondition"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(op) = comparison_operator(source, node) else {
            return;
        };
        let st = style(config);
        let Some(left) = node.child_by_field_name("left") else {
            return;
        };
        let Some(right) = node.child_by_field_name("right") else {
            return;
        };
        if skippable(source, node, &st, op, left, right) {
            return;
        }
        yoda_report(
            self,
            source,
            node,
            op,
            left,
            right,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(YodaCondition, "cops/style/yoda_condition");
}
