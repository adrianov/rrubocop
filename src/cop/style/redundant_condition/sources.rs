//! `cond || branch` form assembly for Style/RedundantCondition corrections.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver};
use crate::parse::source::SourceFile;

use super::branches::{
    branches_have_assignment, branches_have_method, is_true_literal, src_of,
};
use super::correction::{dotted_call, is_arithmetic, pair_branches, require_parentheses, wrap_arg};

pub(crate) fn make_ternary_form(
    source: &SourceFile,
    node: Node<'_>,
    condition: Node<'_>,
    if_br: Node<'_>,
    else_br: Node<'_>,
) -> String {
    let arithmetic = is_arithmetic(source, if_br);
    let lhs = if_source(source, node, condition, if_br, arithmetic);
    let rhs = else_source(source, node, if_br, else_br, arithmetic);
    let mut form = format!("{lhs} || {rhs}");
    if dotted_call(node.parent()) {
        form = format!("({form})");
    }
    form
}

pub(crate) fn if_source(
    source: &SourceFile,
    node: Node<'_>,
    condition: Node<'_>,
    if_br: Node<'_>,
    arithmetic: bool,
) -> String {
    let if_text = src_of(source, if_br);
    let method_form = method_form_branches(source, node);
    if method_form && unwrap_method_parens_needed(if_br) {
        return if_text.strip_suffix(')').unwrap_or(&if_text).to_string();
    }
    if arithmetic {
        return arithmetic_lhs(source, if_br);
    }
    if is_true_literal(if_br) {
        return predicate_lhs(source, condition);
    }
    if_text
}

fn method_form_branches(source: &SourceFile, node: Node<'_>) -> bool {
    pair_branches(source, node)
        .is_some_and(|(a, b)| branches_have_method(source, a, b))
}

fn unwrap_method_parens_needed(if_br: Node<'_>) -> bool {
    super::branches::parenthesized_call(if_br)
}

fn arithmetic_lhs(source: &SourceFile, if_br: Node<'_>) -> String {
    let recv = call_receiver(if_br)
        .map(|r| src_of(source, r))
        .unwrap_or_default();
    let op = if_br
        .child_by_field_name("operator")
        .map(|o| src_of(source, o))
        .unwrap_or_default();
    let arg = argument_nodes(if_br)
        .first()
        .map(|a| src_of(source, *a))
        .unwrap_or_default();
    format!("{recv} {op} ({arg}")
}

fn predicate_lhs(source: &SourceFile, condition: Node<'_>) -> String {
    if argument_nodes(condition).is_empty() {
        return src_of(source, condition);
    }
    wrap_arguments_with_parens(source, condition)
}

pub(crate) fn wrap_arguments_with_parens(source: &SourceFile, condition: Node<'_>) -> String {
    // Reference slices the source: method part ends at the selector, argument
    // part runs from the first argument to the end.
    let bytes = source.as_bytes();
    let start = condition.start_byte();
    let end = condition.end_byte();
    let method = method_part(bytes, condition, start, end);
    let args = args_part(bytes, condition, end);
    format!("{method}({args})")
}

fn method_part(
    bytes: &[u8],
    condition: Node<'_>,
    start: usize,
    end: usize,
) -> String {
    let method_end = condition
        .child_by_field_name("method")
        .map(|m| m.end_byte())
        .unwrap_or(end);
    String::from_utf8_lossy(&bytes[start..method_end]).into_owned()
}

fn args_part(bytes: &[u8], condition: Node<'_>, end: usize) -> String {
    let method_end = condition
        .child_by_field_name("method")
        .map(|m| m.end_byte())
        .unwrap_or(end);
    let arg_start = argument_nodes(condition)
        .first()
        .map(|a| a.start_byte())
        .unwrap_or(method_end);
    String::from_utf8_lossy(&bytes[arg_start..end]).into_owned()
}

pub(crate) fn else_source(
    source: &SourceFile,
    node: Node<'_>,
    if_br: Node<'_>,
    else_br: Node<'_>,
    arithmetic: bool,
) -> String {
    if arithmetic {
        return else_arithmetic(source, else_br);
    }
    let method_form = method_form_branches(source, node);
    if method_form {
        return else_method_form(source, else_br);
    }
    else_plain(source, node, if_br, else_br)
}

fn else_arithmetic(source: &SourceFile, else_br: Node<'_>) -> String {
    argument_nodes(else_br)
        .first()
        .map(|a| format!("{})", src_of(source, *a)))
        .unwrap_or_else(|| ")".to_string())
}

fn else_method_form(source: &SourceFile, else_br: Node<'_>) -> String {
    argument_nodes(else_br)
        .first()
        .map(|a| wrap_arg(source, *a))
        .unwrap_or_default()
}

fn else_plain(source: &SourceFile, node: Node<'_>, if_br: Node<'_>, else_br: Node<'_>) -> String {
    if require_parentheses(else_br) {
        return format!("({})", src_of(source, else_br));
    }
    if let Some(rendered) = else_dotted_call(source, else_br) {
        return rendered;
    }
    if pair_branches(source, node)
        .is_some_and(|(a, b)| branches_have_assignment(source, a, b))
    {
        if let Some(expr) = else_br.child_by_field_name("right") {
            return wrap_arg(source, expr);
        }
    }
    let _ = (if_br, node);
    src_of(source, else_br)
}

fn else_dotted_call(source: &SourceFile, else_br: Node<'_>) -> Option<String> {
    let method = dotted_call_name(source, else_br)?;
    let args: Vec<String> = argument_nodes(else_br)
        .iter()
        .map(|a| src_of(source, *a))
        .collect();
    Some(format!("{method}({})", args.join(", ")))
}

/// `x.method(args)` without wrapping parens and not a setter.
fn dotted_call_name(source: &SourceFile, else_br: Node<'_>) -> Option<String> {
    if !dotted_call(Some(else_br))
        || argument_nodes(else_br).is_empty()
        || super::branches::parenthesized_call(else_br)
    {
        return None;
    }
    let name = call_method_name(source, else_br)?;
    let method = String::from_utf8_lossy(name).into_owned();
    if method.ends_with('=') {
        return None;
    }
    Some(method)
}
