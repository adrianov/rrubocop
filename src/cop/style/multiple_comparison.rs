//! Style/MultipleComparison — `Array#include?` over repeated `==` on one
//! variable (the Style variant; distinct from Lint/MultipleComparison).

use tree_sitter::Node;

use crate::cop::shared::{named_kids, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MultipleComparison;

const MSG: &str = "Avoid comparing a variable with multiple items in a conditional, \
                   use `Array#include?` instead.";

fn binary_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    Some(node_bytes(source, node.child_by_field_name("operator")?))
}

struct Comparison<'a> {
    var: Node<'a>,
    value: Node<'a>,
}

/// `(x == y)` where one side is a local variable or a call.
fn simple_comparison<'a>(source: &SourceFile, node: Node<'a>) -> Option<Comparison<'a>> {
    if binary_op(source, node)? != b"==" {
        return None;
    }
    let kids = named_kids(node);
    let (lhs, rhs) = match kids.as_slice() {
        [l, r] => (*l, *r),
        _ => return None,
    };
    is_var_side(source, lhs).then(|| Comparison { var: lhs, value: rhs })
        .or_else(|| {
            is_var_side(source, rhs).then(|| Comparison {
                var: rhs,
                value: lhs,
            })
        })
}

/// Local variable reference or a call (`RuboCop lvar | call`).
fn is_var_side(_source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "identifier" => true,
        "call" | "command" | "command_call" => call_method_name_has_receiver(node),
        _ => false,
    }
}

fn call_method_name_has_receiver(node: Node<'_>) -> bool {
    node.child_by_field_name("receiver").is_some()
}

/// Flatten an `||` chain into its leaf conditions.
fn or_leaves<'a>(node: Node<'a>, source: &SourceFile) -> Vec<Node<'a>> {
    if node.kind() == "binary" && binary_op(source, node) == Some(b"||") {
        let kids = named_kids(node);
        let mut out = Vec::new();
        for kid in kids {
            out.extend(or_leaves(kid, source));
        }
        return out;
    }
    vec![node]
}

fn is_or_root(node: Node<'_>, source: &SourceFile) -> bool {
    let mut cur = node.parent();
    while let Some(parent) = cur {
        if parent.kind() == "binary" && binary_op(source, parent) == Some(b"||") {
            return false;
        }
        cur = parent.parent();
    }
    true
}

struct Offending<'a> {
    var: Node<'a>,
    values: Vec<Node<'a>>,
}

/// Collect comparisons over a single variable; `None` aborts the whole scan
/// (`a == b`, two different variables, or a method-comparison when allowed).
fn find_offending<'a>(
    source: &'a SourceFile,
    leaves: &[Node<'a>],
    allow_methods: bool,
) -> Option<Offending<'a>> {
    let mut first_var: Option<(&'a [u8], Node<'a>)> = None;
    let mut values = Vec::new();
    for leaf in leaves {
        let cmp = offending_leaf(source, *leaf, allow_methods)?;
        let name = node_bytes(source, cmp.var);
        match first_var {
            Some((first, _)) if first != name => return None,
            Some(_) => {}
            None => first_var = Some((name, cmp.var)),
        }
        values.push(cmp.value);
    }
    let (_, var) = first_var?;
    Some(Offending { var, values })
}

/// A leaf that participates; bail-out rules abort the whole scan.
fn offending_leaf<'a>(
    source: &'a SourceFile,
    leaf: Node<'a>,
    allow_methods: bool,
) -> Option<Comparison<'a>> {
    let cmp = simple_comparison(source, leaf)?;
    // `(send lvar :== lvar)` bails out entirely (reference parity).
    if cmp.var.kind() == "identifier" && cmp.value.kind() == "identifier" {
        return None;
    }
    if cmp.value.kind() == "call" && allow_methods {
        return None;
    }
    Some(cmp)
}

impl Cop for MultipleComparison {
    fn name(&self) -> &'static str {
        "Style/MultipleComparison"
    }

    fn supports_autocorrect(&self) -> bool {
        true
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
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if binary_op(source, node) != Some(b"||") || !is_or_root(node, source) {
            return;
        }
        let leaves = or_leaves(node, source);
        // `find_offending` already bails on any non-comparison leaf.
        let (allow_methods, threshold) = limits(config);
        let Some(offending) = find_offending(source, &leaves, allow_methods) else {
            return;
        };
        if offending.values.len() >= threshold {
            emit_offense(self, source, node, &offending, corrections, diagnostics);
        }
    }
}

/// (AllowMethodComparison, ComparisonsThreshold).
fn limits(config: &CopConfig) -> (bool, usize) {
    (
        config.get_bool("AllowMethodComparison", true),
        config.get_usize("ComparisonsThreshold", 2),
    )
}

/// `a == 1 || a == 2 || a == 3` → `[1, 2, 3].include?(a)` replacement.
fn emit_offense(
    cop: &MultipleComparison,
    source: &SourceFile,
    node: Node<'_>,
    offending: &Offending<'_>,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (start, end) = offense_span(node, offending);
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = first_line_width(source, start, end);
    diag.correctable = true;
    let fix = format!(
        "[{}].include?({})",
        value_list(source, offending),
        argument_text(source, offending)
    );
    push_replace(&mut corrections, start, end, fix, cop.name());
    diag.corrected = true;
    diagnostics.push(diag);
}

/// Visible width of the first line of the span.
fn first_line_width(source: &SourceFile, start: usize, end: usize) -> usize {
    String::from_utf8_lossy(&source.as_bytes()[start..end])
        .lines()
        .next()
        .map_or(1, |l| l.chars().count())
}

/// `, `-joined source of the compared values.
fn value_list(source: &SourceFile, offending: &Offending<'_>) -> String {
    offending
        .values
        .iter()
        .map(|v| node_text_bytes(source, *v))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Span from the first compared value's parenthesized expression to the last's.
fn offense_span(node: Node<'_>, offending: &Offending<'_>) -> (usize, usize) {
    let start = offending
        .values
        .first()
        .and_then(|v| v.parent())
        .map(|p| p.start_byte())
        .unwrap_or(node.start_byte());
    let end = offending
        .values
        .last()
        .and_then(|v| v.parent())
        .map(|p| p.end_byte())
        .unwrap_or(node.end_byte());
    (start, end)
}

fn argument_text(source: &SourceFile, offending: &Offending<'_>) -> String {
    if offending.var.kind() == "identifier" {
        String::from_utf8_lossy(node_bytes(source, offending.var)).into_owned()
    } else {
        node_text_bytes(source, offending.var)
    }
}

fn node_text_bytes(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MultipleComparison, "cops/style/multiple_comparison");

    #[test]
    fn allow_method_comparison_false() {
        let config = CopConfig {
            options: std::iter::once((
                "AllowMethodComparison".to_string(),
                serde_yml::Value::Bool(false),
            ))
            .collect(),
            ..CopConfig::default()
        };
        crate::testutil::assert_cop_offenses_full_with_config(
            &MultipleComparison,
            b"foo if a == b.x? || a == b.y?\n       ^^^^^^^^^^^^^^^^^^^^^^^^ Style/MultipleComparison: Avoid comparing a variable with multiple items in a conditional, use `Array#include?` instead.\n",
            config,
        );
    }

    #[test]
    fn comparisons_threshold_three() {
        let config = CopConfig {
            options: std::iter::once((
                "ComparisonsThreshold".to_string(),
                serde_yml::Value::from(3u64),
            ))
            .collect(),
            ..CopConfig::default()
        };
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &MultipleComparison,
            b"foo if a == 'a' || a == 'b'\n",
            config,
        );
    }
}
