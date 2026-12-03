#![allow(dead_code)]
//! Heuristic matchers for breadth-first Style cops.
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;
use tree_sitter::Node;

pub fn matches_if_with_semicolon(source: &SourceFile, node: Node<'_>, _config: &CopConfig) -> bool {
    if !matches!(node.kind(), "if" | "unless") {
        return false;
    }
    let mut cur = node.walk();
    let Some(then_n) = node.children(&mut cur).find(|ch| ch.kind() == "then") else {
        return false;
    };
    source.as_bytes()[then_n.start_byte()..then_n.end_byte()].starts_with(b";")
}

pub fn matches_one_line_conditional(
    _source: &SourceFile,
    node: Node<'_>,
    _config: &CopConfig,
) -> bool {
    if !matches!(node.kind(), "if" | "unless") {
        return false;
    }
    if node.start_position().row != node.end_position().row {
        return false;
    }
    if node.kind() == "elsif" {
        return false;
    }
    let Some(else_n) = else_child(node) else {
        return false;
    };
    if named_count(else_n) == 0 {
        return false;
    }
    // Multi-statement then body — RuboCop skips (`if_branch.begin_type?`).
    consequence_then(node).map_or(true, |t| named_count(t) < 2)
}

fn else_child(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.children(&mut cur).find(|ch| ch.kind() == "else")
}

fn consequence_then(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("consequence").or_else(|| {
        let mut cur = node.walk();
        node.children(&mut cur).find(|ch| ch.kind() == "then")
    })
}

fn named_count(node: Node<'_>) -> usize {
    let mut cur = node.walk();
    node.named_children(&mut cur).count()
}

pub fn matches_stabby_lambda_parentheses(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> bool {
    if node.kind() != "lambda" {
        return false;
    }
    let Some(params) = node.child_by_field_name("parameters") else {
        return false;
    };
    let has_parens = source.as_bytes()[params.start_byte()..params.end_byte()].starts_with(b"(");
    match config.get_str("EnforcedStyle", "require_parentheses") {
        "require_parentheses" => !has_parens,
        "require_no_parentheses" => has_parens,
        _ => false,
    }
}

pub fn matches_ternary_parentheses(
    _source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> bool {
    if node.kind() != "conditional" {
        return false;
    }
    let Some(cond) = node.child_by_field_name("condition") else {
        return false;
    };
    let paren = cond.kind() == "parenthesized_statements";
    if paren && is_safe_assignment(cond) {
        return !config.get_bool("AllowSafeAssignment", true);
    }
    match config.get_str("EnforcedStyle", "require_no_parentheses") {
        "require_no_parentheses" => paren,
        "require_parentheses" => !paren,
        "require_parentheses_when_complex" => {
            if complex_condition(cond) {
                !paren
            } else {
                paren
            }
        }
        _ => false,
    }
}

fn is_safe_assignment(cond: Node<'_>) -> bool {
    let mut cur = cond.walk();
    let kids: Vec<_> = cond.named_children(&mut cur).collect();
    kids.len() == 1 && matches!(kids[0].kind(), "assignment" | "operator_assignment")
}

fn complex_condition(cond: Node<'_>) -> bool {
    if cond.kind() == "parenthesized_statements" {
        let mut cur = cond.walk();
        return cond.named_children(&mut cur).any(complex_condition);
    }
    !non_complex(cond)
}

fn non_complex(cond: Node<'_>) -> bool {
    matches!(
        cond.kind(),
        "identifier"
            | "constant"
            | "instance_variable"
            | "class_variable"
            | "global_variable"
            | "true"
            | "false"
            | "nil"
            | "integer"
            | "float"
            | "self"
            | "scope_resolution"
            | "yield"
            | "element_reference"
    ) || non_complex_call(cond)
}

fn non_complex_call(node: Node<'_>) -> bool {
    if node.kind() != "call" {
        return false;
    }
    node.child_by_field_name("method")
        .map_or(true, |m| m.kind() != "operator")
}
