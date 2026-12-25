//! Style/NegatedUnless — prefer `if` over `unless` with a negated condition.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct NegatedUnless;

fn has_negation_op(source: &SourceFile, node: Node<'_>) -> bool {
    // single_negative? matches only `!` sends — `not` is not covered.
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| node_bytes(source, c) == b"!")
}

/// `begin` unwrap (RuboCop: `condition.children.last while begin_type?`).
fn unwrap_parens<'a>(_source: &SourceFile, node: Node<'a>) -> Node<'a> {
    let mut cur = node.kind();
    let mut out = node;
    while cur == "parenthesized_statements" {
        let Some(inner) = out.child_by_field_name("body").or_else(|| named_last(out)) else {
            break;
        };
        out = inner;
        cur = out.kind();
    }
    out
}

fn named_last(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    let kids: Vec<Node<'_>> = node.named_children(&mut cur).collect();
    kids.last().copied()
}

/// RuboCop `NegativeConditional#single_negative?`:
/// unary negation whose operand is not itself a negation.
fn single_negative<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() != "unary" || !has_negation_op(source, node) {
        return None;
    }
    let operand = node.child_by_field_name("operand")?;
    if operand.kind() == "unary" && has_negation_op(source, operand) {
        return None;
    }
    Some(operand)
}

fn has_else_child(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur).any(|c| c.kind() == "else")
}

fn modifier_form(node: Node<'_>) -> bool {
    node.kind() == "unless_modifier"
}
fn style_skipped(style: &str, node: Node<'_>) -> bool {
    (style == "prefix" && modifier_form(node)) || (style == "postfix" && !modifier_form(node))
}

/// Condition operand after `begin` unwrapping; `None` for an empty `()`
/// condition or a non-negated / double-negated condition.
fn negated_operand<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let cond = unwrap_parens(source, node.child_by_field_name("condition")?);
    if cond.kind() == "parenthesized_statements" && named_last(cond).is_none() {
        return None;
    }
    let operand = single_negative(source, cond)?;
    Some((cond, operand))
}

/// Rewrites `unless !x` to `if x`; false when no `unless` keyword was found.
fn push_unless_swap(
    corr: &mut Vec<Correction>,
    source: &SourceFile,
    node: Node<'_>,
    cond: Node<'_>,
    operand: Node<'_>,
    cop_name: &'static str,
) -> bool {
    let Some((kw_start, kw_end)) = unless_keyword(source, node) else {
        return false;
    };
    corr.push(Correction {
        start: kw_start,
        end: kw_end,
        replacement: "if".into(),
        cop_name,
        cop_index: 0,
    });
    corr.push(Correction {
        start: cond.start_byte(),
        end: cond.end_byte(),
        replacement: String::from_utf8_lossy(
            &source.as_bytes()[operand.start_byte()..operand.end_byte()],
        )
        .into_owned(),
        cop_name,
        cop_index: 0,
    });
    true
}

fn unless_keyword<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<(usize, usize)> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| node_bytes(source, *c) == b"unless")
        .map(|c| (c.start_byte(), c.end_byte()))
}

impl Cop for NegatedUnless {
    fn name(&self) -> &'static str {
        "Style/NegatedUnless"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["unless", "unless_modifier"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let style = config.get_str("EnforcedStyle", "both");
        // `unless` with an else branch cannot be rewritten.
        if style_skipped(style, node) || has_else_child(node) {
            return;
        }
        let Some((cond, operand)) = negated_operand(source, node) else {
            return;
        };
        let msg = "Favor `if` over `unless` for negative conditions.".to_string();
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        if let Some(corr) = corrections.as_deref_mut() {
            if push_unless_swap(corr, source, node, cond, operand, self.name()) {
                diag.corrected = true;
            }
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NegatedUnless, "cops/style/negated_unless");
    fn cfg(key: &str, value: serde_yml::Value) -> CopConfig {
        let mut c = CopConfig::default();
        c.options.insert(key.into(), value);
        c
    }

    #[test]
    fn prefix_style_skips_modifier() {
        let mut c = cfg("EnforcedStyle", "prefix".into());
        c.options
            .insert("EnforcedStyle".into(), serde_yml::Value::from("prefix"));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &NegatedUnless,
            b"bar unless !foo\n",
            c,
        );
    }

    #[test]
    fn postfix_style_skips_prefix_form() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &NegatedUnless,
            b"unless !foo\n  bar\nend\n",
            cfg("EnforcedStyle", "postfix".into()),
        );
    }
}
