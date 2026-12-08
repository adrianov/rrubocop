//! Cases where parentheses must stay.

use tree_sitter::Node;

use crate::cop::shared::{named_kids, node_bytes};
use crate::parse::source::SourceFile;

pub(super) fn syntax(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    matches!(parent.kind(), "while_modifier" | "until_modifier")
        || defined_arg(source, parent)
        || bare_call_arg(node)
}

/// `defined?(Const)` — parens are part of the unary form, not redundant.
fn defined_arg(source: &SourceFile, parent: Node<'_>) -> bool {
    parent.kind() == "unary"
        && parent
            .child_by_field_name("operator")
            .is_some_and(|op| node_bytes(source, op) == b"defined?")
}

fn bare_call_arg(begin: Node<'_>) -> bool {
    let Some(list) = begin.parent().filter(|p| p.kind() == "argument_list") else {
        return false;
    };
    let Some(call) = list.parent() else {
        return false;
    };
    if !matches!(
        call.kind(),
        "call" | "command" | "command_call" | "super" | "yield"
    ) {
        return false;
    }
    list_is_bare_begin(list, begin)
}

fn list_is_bare_begin(list: Node<'_>, begin: Node<'_>) -> bool {
    let mut cur = list.walk();
    if list.children(&mut cur).next().is_some_and(|c| c.kind() == "(") {
        return false;
    }
    let named = named_kids(list);
    named.len() == 1 && named[0].id() == begin.id()
}
