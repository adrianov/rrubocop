//! change-method / reversible-block ancestry checks.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, node_bytes};
use crate::parse::source::SourceFile;

pub(super) fn in_change_method(source: &SourceFile, node: Node<'_>) -> bool {
    let mut p = node.parent();
    while let Some(n) = p {
        if n.kind() == "method" {
            return n
                .child_by_field_name("name")
                .is_some_and(|name| node_bytes(source, name) == b"change");
        }
        p = n.parent();
    }
    false
}

pub(super) fn in_reversible_block(source: &SourceFile, node: Node<'_>) -> bool {
    let mut p = node.parent();
    while let Some(n) = p {
        if matches!(n.kind(), "block" | "do_block") {
            if let Some(send) = n.parent().filter(|p| matches!(p.kind(), "call" | "command")) {
                if matches!(
                    call_method_name(source, send),
                    Some(b"reversible" | b"up_only")
                ) {
                    return true;
                }
            }
        }
        if matches!(n.kind(), "call" | "command")
            && matches!(
                call_method_name(source, n),
                Some(b"reversible" | b"up_only")
            )
        {
            return true;
        }
        p = n.parent();
    }
    false
}
