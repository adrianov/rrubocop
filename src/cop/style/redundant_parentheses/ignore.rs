//! Cases where parentheses must stay.

use tree_sitter::Node;

use crate::cop::shared::named_kids;

pub(super) fn syntax(node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    matches!(parent.kind(), "while_modifier" | "until_modifier") || bare_call_arg(node)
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
