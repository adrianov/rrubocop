//! Match `pluck(...).uniq` call chains.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, method_node};
use crate::parse::source::SourceFile;

fn is_const_recv(_source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "constant" | "scope_resolution")
}

fn inside_block(node: Node<'_>) -> bool {
    let mut p = node.parent();
    while let Some(n) = p {
        if matches!(n.kind(), "block" | "do_block") {
            return true;
        }
        p = n.parent();
    }
    false
}

fn pluck_recv<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let pluck = call_receiver(node)?;
    matches!(pluck.kind(), "call" | "command" | "command_call")
        .then_some(pluck)
        .filter(|p| call_method_name(source, *p) == Some(b"pluck"))
}

fn conservative_ok(source: &SourceFile, pluck: Node<'_>, conservative: bool) -> bool {
    !conservative
        || call_receiver(pluck).is_some_and(|recv| is_const_recv(source, recv))
}

pub(super) fn pluck_uniq<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    conservative: bool,
) -> Option<(Node<'a>, Node<'a>)> {
    if call_method_name(source, node) != Some(b"uniq") || inside_block(node) {
        return None;
    }
    let pluck = pluck_recv(source, node)?;
    if !conservative_ok(source, pluck, conservative) {
        return None;
    }
    Some((pluck, method_node(node)?))
}
