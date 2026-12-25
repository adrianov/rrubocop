//! Synonymy detection for Style/RedundantCondition: decides when a
//! conditional's branches make the condition itself redundant.

use tree_sitter::Node;

use crate::cop::shared::argument_nodes;
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

use super::branches::{
    branches_have_assignment, branches_have_method, is_hash_key_access, is_true_literal,
    predicate_condition, plain_if, same_source,
};

pub(crate) fn synonymous(
    source: &SourceFile,
    node: Node<'_>,
    condition: Node<'_>,
    if_br: Node<'_>,
    else_br: Node<'_>,
    config: &CopConfig,
) -> bool {
    same_as_branch(source, condition, if_br)
        || predicate_form(source, node, condition, if_br, else_br, config)
        || assignment_form(source, condition, if_br, else_br)
        || method_form(source, condition, if_br, else_br)
}

/// e.g. `if var; var; else 'foo'; end`
fn same_as_branch(source: &SourceFile, condition: Node<'_>, if_br: Node<'_>) -> bool {
    same_source(source, condition, if_br)
}

/// e.g. `a.nil? ? true : a`
fn predicate_form(
    source: &SourceFile,
    node: Node<'_>,
    condition: Node<'_>,
    if_br: Node<'_>,
    else_br: Node<'_>,
    config: &CopConfig,
) -> bool {
    let ternary_or_if = node.kind() == "conditional" || plain_if(source, node);
    ternary_or_if
        && predicate_condition(source, condition, config)
        && is_true_literal(if_br)
        && !is_true_literal(else_br)
}

/// e.g. `if foo; @value = foo; else @value = bar; end`
fn assignment_form(
    source: &SourceFile,
    condition: Node<'_>,
    if_br: Node<'_>,
    else_br: Node<'_>,
) -> bool {
    branches_have_assignment(source, if_br, else_br)
        && if_br
            .child_by_field_name("right")
            .is_some_and(|rhs| same_source(source, condition, rhs))
}

/// e.g. `if foo; test.value = foo; else test.value = bar; end`
fn method_form(
    source: &SourceFile,
    condition: Node<'_>,
    if_br: Node<'_>,
    else_br: Node<'_>,
) -> bool {
    branches_have_method(source, if_br, else_br)
        && !is_hash_key_access(if_br)
        && argument_nodes(if_br)
            .first()
            .is_some_and(|arg| same_source(source, condition, *arg))
}

pub(crate) fn else_single_line(node: Node<'_>) -> bool {
    node.start_position().row == node.end_position().row
}

pub(crate) fn node_has_comment(node: Node<'_>) -> bool {
    let Some(root) = root_of(node) else {
        return false;
    };
    let (start, end) = (node.start_byte(), node.end_byte());
    let mut found = false;
    crate::cop::shared::for_each_descendant(root, |n| {
        if !found
            && n.kind() == "comment"
            && n.start_byte() >= start
            && n.end_byte() <= end
        {
            found = true;
        }
    });
    found
}

fn root_of(node: Node<'_>) -> Option<Node<'_>> {
    let mut root = node;
    while let Some(p) = root.parent() {
        root = p;
    }
    Some(root)
}
