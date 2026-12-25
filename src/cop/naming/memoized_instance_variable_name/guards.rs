//! `defined?(@ivar)` guard form:
//! `return @ivar if defined?(@ivar); @ivar = ...` inside a method body.

use tree_sitter::Node;

use super::MemoizedInstanceVariableName;
use crate::cop::shared::node_bytes;
use crate::cop::CopConfig;
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub fn check_defined(
    cop: &MemoizedInstanceVariableName,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    if !is_defined_query(source, node) {
        return;
    }
    let Some(operand) = defined_ivar_operand(node) else {
        return;
    };
    let ivar = node_bytes(source, operand).to_vec();
    let Some((method_node, method_name)) = super::find_definition(source, node) else {
        return;
    };
    let Some((return_ivar, assign_left)) = guard_sites(source, node, method_node, &ivar) else {
        return;
    };
    let style = config.get_str("EnforcedStyleForLeadingUnderscores", "disallowed");
    let var = String::from_utf8_lossy(&ivar).into_owned();
    let ivar_name = var.strip_prefix('@').unwrap_or(&var);
    if super::matches_method(&method_name, ivar_name, style) {
        return;
    }
    report_guard_mismatch(
        cop,
        source,
        style,
        &method_name,
        &var,
        [operand, return_ivar, assign_left],
        diagnostics,
        corrections,
    );
}

fn is_defined_query(source: &SourceFile, node: Node<'_>) -> bool {
    node.child_by_field_name("operator")
        .is_some_and(|o| node_bytes(source, o) == b"defined?")
}

/// The `@ivar` argument of `defined?(@ivar)` (parens are transparent).
fn defined_ivar_operand(node: Node<'_>) -> Option<Node<'_>> {
    let operand = node.child_by_field_name("operand")?;
    match operand.kind() {
        "instance_variable" => Some(operand),
        "parenthesized_statements" => {
            let mut cur = operand.walk();
            operand
                .named_children(&mut cur)
                .find(|c| c.kind() == "instance_variable")
        }
        _ => None,
    }
}

/// The guard `if`/`if_modifier` at `first`: condition is this `defined?` node,
/// no else branch, consequence `return @ivar`.
fn guard_return_ivar<'a>(
    source: &'a SourceFile,
    first: Node<'a>,
    defined_start: usize,
    ivar: &[u8],
) -> Option<Node<'a>> {
    let cond = first.child_by_field_name("condition")?;
    if cond.kind() != "unary" || cond.start_byte() != defined_start {
        return None;
    }
    let consequence = match first.kind() {
        "if_modifier" => first.child_by_field_name("body")?,
        "if" => {
            if first.child_by_field_name("alternative").is_some() {
                return None;
            }
            first.child_by_field_name("consequence")?
        }
        _ => return None,
    };
    if !matches!(consequence.kind(), "return" | "return_command") {
        return None;
    }
    find_matching_ivar(source, consequence, ivar)
}

/// First `instance_variable` descendant whose text is exactly `ivar`
/// (the value sits inside the return's `argument_list`).
fn find_matching_ivar<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    ivar: &[u8],
) -> Option<Node<'a>> {
    if node.kind() == "instance_variable" && node_bytes(source, node) == ivar {
        return Some(node);
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .find_map(|c| find_matching_ivar(source, c, ivar))
}

fn is_ivar_assignment(source: &SourceFile, node: Node<'_>, ivar: &[u8]) -> bool {
    if node.kind() != "assignment" {
        return false;
    }
    node.child_by_field_name("left")
        .is_some_and(|left| left.kind() == "instance_variable" && node_bytes(source, left) == ivar)
}

/// `(return-@ivar site, assignment-left)` pair found in the method body.
fn guard_sites<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    method_node: Node<'a>,
    ivar: &[u8],
) -> Option<(Node<'a>, Node<'a>)> {
    let stmts = method_body_stmts(method_node)?;
    let first = *stmts.first()?;
    let return_ivar = guard_return_ivar(source, first, node.start_byte(), ivar)?;
    let assign_left = assignment_left(source, &stmts, ivar)?;
    Some((return_ivar, assign_left))
}

fn method_body_stmts<'a>(method_node: Node<'a>) -> Option<Vec<Node<'a>>> {
    let body = method_node.child_by_field_name("body")?;
    let mut cur = body.walk();
    Some(body.named_children(&mut cur).collect())
}

fn assignment_left<'a>(
    source: &'a SourceFile,
    stmts: &[Node<'a>],
    ivar: &[u8],
) -> Option<Node<'a>> {
    stmts.iter().skip(1).find_map(|s| {
        is_ivar_assignment(source, *s, ivar).then(|| s.child_by_field_name("left").unwrap())
    })
}

#[allow(clippy::too_many_arguments)]
fn report_guard_mismatch(
    cop: &MemoizedInstanceVariableName,
    source: &SourceFile,
    style: &str,
    method_name: &str,
    var: &str,
    sites: [Node<'_>; 3],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let positions: Vec<(usize, usize, &str)> = sites
        .iter()
        .map(|n| {
            let (line, column) = super::line_col_of(source, *n);
            (line, column, var)
        })
        .collect();
    super::report_ivar_offenses(
        cop,
        source,
        &positions,
        method_name,
        style,
        &sites,
        diagnostics,
        corrections,
    );
}
