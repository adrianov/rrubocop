//! Style/TernaryParentheses — parentheses around ternary conditions.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct TernaryParentheses;

impl Cop for TernaryParentheses {
    fn name(&self) -> &'static str {
        "Style/TernaryParentheses"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["conditional"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(condition) = ternary_condition(node) else {
            return;
        };
        if only_closing_paren_last_line(source, condition) {
            return;
        }
        if !offense(source, condition, config) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            message(condition, config).to_string(),
        ));
    }
}

fn ternary_condition(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).next()
}

fn parenthesized(condition: Node<'_>) -> bool {
    condition.kind() == "parenthesized_statements"
}

fn offense(source: &SourceFile, condition: Node<'_>, config: &CopConfig) -> bool {
    if parenthesized_modifier(condition) {
        return false;
    }
    if safe_assignment(condition) {
        return !config.get_bool("AllowSafeAssignment", true);
    }
    let parens = parenthesized(condition);
    match config.get_str("EnforcedStyle", "require_no_parentheses") {
        "require_parentheses" => !parens,
        "require_parentheses_when_complex" => {
            if complex_condition(source, condition) {
                !parens
            } else {
                parens
            }
        }
        // require_no_parentheses (default)
        _ => parens,
    }
}

fn parenthesized_modifier(condition: Node<'_>) -> bool {
    if !parenthesized(condition) {
        return false;
    }
    let mut cur = condition.walk();
    condition
        .named_children(&mut cur)
        .next()
        .is_some_and(|inner| {
            matches!(
                inner.kind(),
                "if_modifier" | "unless_modifier" | "while_modifier" | "until_modifier"
            )
        })
}

fn safe_assignment(condition: Node<'_>) -> bool {
    if !parenthesized(condition) {
        return false;
    }
    let mut cur = condition.walk();
    condition
        .named_children(&mut cur)
        .next()
        .is_some_and(|n| matches!(n.kind(), "assignment" | "operator_assignment"))
}

fn complex_condition(source: &SourceFile, condition: Node<'_>) -> bool {
    if parenthesized(condition) {
        let mut cur = condition.walk();
        return condition
            .named_children(&mut cur)
            .any(|child| complex_condition(source, child));
    }
    !non_complex(source, condition)
}

fn non_complex(source: &SourceFile, condition: Node<'_>) -> bool {
    matches!(
        condition.kind(),
        "identifier"
            | "instance_variable"
            | "class_variable"
            | "global_variable"
            | "constant"
            | "scope_resolution"
            | "true"
            | "false"
            | "nil"
            | "self"
            | "yield"
    ) || non_complex_call(source, condition)
}

fn non_complex_call(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "call" {
        return false;
    }
    // Operator calls are complex, except `[]`.
    if let Some(op) = node.child_by_field_name("operator") {
        return node_bytes(source, op) == b"[]" || node_bytes(source, op) == b"&.";
    }
    // Safe-nav with method still counts as a normal call for complexity.
    true
}

fn only_closing_paren_last_line(source: &SourceFile, condition: Node<'_>) -> bool {
    String::from_utf8_lossy(node_bytes(source, condition))
        .lines()
        .next_back()
        .is_some_and(|l| l.trim() == ")")
}

fn message(condition: Node<'_>, config: &CopConfig) -> &'static str {
    match config.get_str("EnforcedStyle", "require_no_parentheses") {
        "require_parentheses_when_complex" => {
            if parenthesized(condition) {
                "Only use parentheses for ternary expressions with complex conditions."
            } else {
                "Use parentheses for ternary expressions with complex conditions."
            }
        }
        "require_parentheses" => "Use parentheses for ternary conditions.",
        _ => "Omit parentheses for ternary conditions.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(TernaryParentheses, "cops/style/ternary_parentheses");
}
