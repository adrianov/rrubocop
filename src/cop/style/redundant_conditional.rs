//! Style/RedundantConditional — `c == d ? true : false` → `c == d`.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_conditional.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantConditional;

const MSG: &str = "This conditional expression can just be replaced by `%s`.";

const COMPARISON_OPERATORS: &[&[u8]] = &[
    b"==", b"===", b"!=", b"<=", b">=", b">", b"<",
];

/// `then`/`else` clause wrappers hold the branch value when single-statement.
fn unwrap_branch(node: Node<'_>) -> Node<'_> {
    if matches!(node.kind(), "then" | "else") {
        let mut cur = node.walk();
        let kids: Vec<_> = node.named_children(&mut cur).collect();
        if let [only] = kids.as_slice() {
            return *only;
        }
    }
    node
}

fn is_bool_literal(node: Node<'_>, text: &[u8]) -> bool {
    node.kind() == std::str::from_utf8(text).unwrap_or("")
}

/// `(if (send _ OP _) true false)` / inverted — returns the replacement expression.
/// Unwrap `!(y == 1)` / `(y == 1)` down to the comparison binary node.
fn comparison_of(condition: Node<'_>) -> Option<Node<'_>> {
    match condition.kind() {
        "binary" => Some(condition),
        "unary" => {
            let operand = condition.child_by_field_name("operand")?;
            let inner = operand.named_child(0)?;
            if inner.kind() == "binary" {
                Some(inner)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Unwrapped then/else branches of the conditional.
fn branches(node: Node<'_>) -> Option<(Node<'_>, Node<'_>, Node<'_>)> {
    let condition = node.child_by_field_name("condition")?;
    Some((
        condition,
        unwrap_branch(node.child_by_field_name("consequence")?),
        unwrap_branch(node.child_by_field_name("alternative")?),
    ))
}

fn modifier_form(node: Node<'_>) -> bool {
    if node.kind() != "if" {
        return false;
    }
    let mut cur = node.walk();
    !node
        .children(&mut cur)
        .any(|c| !c.is_named() && c.kind() == "end")
}

fn replacement(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let (condition, consequence, alternative) = branches(node)?;
    let binary = comparison_of(condition)?;
    let op = node_bytes(source, binary.child_by_field_name("operator")?).to_vec();
    if !COMPARISON_OPERATORS.contains(&op.as_slice()) {
        return None;
    }
    let cond_text = condition_text(source, condition, binary)?;
    // Normal form keeps the condition text; the inverted form wraps it in `!(…)`,
    // reproducing the reference's `"!(#{condition})"` replacement.
    branch_text(consequence, alternative, cond_text)
}

/// `true`-branch keeps the text; a swapped literal pair inverts it.
fn branch_text(consequence: Node<'_>, alternative: Node<'_>, cond_text: String) -> Option<String> {
    if is_bool_literal(consequence, b"true") && is_bool_literal(alternative, b"false") {
        Some(cond_text)
    } else if is_bool_literal(consequence, b"false") && is_bool_literal(alternative, b"true") {
        Some(format!("!({cond_text})"))
    } else {
        None
    }
}

/// Normal form keeps the comparison text; an inverted condition wraps it in `!(…)`,
/// reproducing the reference's `"!(#{condition})"` replacement.
fn condition_text(
    source: &SourceFile,
    condition: Node<'_>,
    binary: Node<'_>,
) -> Option<String> {
    if condition.kind() == "unary" {
        let op_text = node_bytes(source, condition.child_by_field_name("operator")?);
        if op_text != b"!" {
            return None;
        }
        Some(format!("!({})", String::from_utf8_lossy(node_bytes(source, binary))))
    } else {
        Some(String::from_utf8_lossy(node_bytes(source, binary)).into_owned())
    }
}


impl Cop for RedundantConditional {
    fn name(&self) -> &'static str {
        "Style/RedundantConditional"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "conditional"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        // Modifier form has no `end` keyword child; elsif forms never dispatch here.
        if modifier_form(node) {
            return;
        }
        let Some(replacement) = replacement(source, node) else {
            return;
        };
        let msg = MSG.replace("%s", &replacement);
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        diag.highlight_length = node.end_byte() - node.start_byte();
        if push_replace(
            &mut corrections,
            node.start_byte(),
            node.end_byte(),
            replacement,
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_comparison_true_false() {
        crate::testutil::assert_cop_offenses_full(
            &RedundantConditional,
            b"c == d ? true : false\n^^^^^^^^^^^^^^^^^^^^^ Style/RedundantConditional: This conditional expression can just be replaced by `c == d`.\n",
        );
    }

    #[test]
    fn flags_inverted_comparison() {
        crate::testutil::assert_cop_offenses_full(
            &RedundantConditional,
            b"c == d ? false : true\n^^^^^^^^^^^^^^^^^^^^^ Style/RedundantConditional: This conditional expression can just be replaced by `!(c == d)`.\n",
        );
    }

    #[test]
    fn flags_if_form() {
        crate::testutil::assert_cop_offenses_full(
            &RedundantConditional,
            b"if c == d\n^^^^^^^^^^^^ Style/RedundantConditional: This conditional expression can just be replaced by `c == d`.\n  true\nelse\n  false\nend\n",
        );
    }

    #[test]
    fn no_offense_fixture() {
        crate::testutil::assert_cop_no_offenses_full(
            &RedundantConditional,
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/cops/style/redundant_conditional/no_offense.rb"
            )),
        );
    }

    #[test]
    fn quiet_on_modifier_form() {
        crate::testutil::assert_cop_no_offenses_full(
            &RedundantConditional,
            b"x = true if c == d\n",
        );
    }

    #[test]
    fn quiet_on_non_comparison() {
        crate::testutil::assert_cop_no_offenses_full(
            &RedundantConditional,
            b"c == d ? 1 : 2\nc == d\n",
        );
    }
}
