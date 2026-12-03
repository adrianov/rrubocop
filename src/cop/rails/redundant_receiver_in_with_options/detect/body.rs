//! with_options block body analysis.

use tree_sitter::Node;

use crate::cop::shared::{call_receiver, node_bytes};
use crate::parse::source::SourceFile;

pub(super) fn block_param_name<'a>(source: &'a SourceFile, block: Node<'_>) -> Option<&'a [u8]> {
    let params = block.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    params
        .named_children(&mut cur)
        .find(|n| n.kind() == "identifier")
        .map(|n| node_bytes(source, n))
}

pub(super) fn nested_block(node: Node<'_>) -> bool {
    let mut found = false;
    crate::cop::shared::for_each_descendant(node, |n| {
        if n.id() != node.id() && matches!(n.kind(), "block" | "do_block") {
            found = true;
        }
    });
    found
}

pub(super) fn block_body(node: Node<'_>) -> Node<'_> {
    node.child_by_field_name("body")
        .or_else(|| {
            let mut cur = node.walk();
            node.named_children(&mut cur)
                .find(|n| matches!(n.kind(), "body_statement" | "block_body"))
        })
        .unwrap_or(node)
}

pub(super) fn all_sends_same_recv(source: &SourceFile, body: Node<'_>, param: &[u8]) -> bool {
    let mut any = false;
    let mut all = true;
    crate::cop::shared::for_each_descendant(body, |n| {
        if !matches!(n.kind(), "call" | "command" | "command_call") {
            return;
        }
        let Some(recv) = call_receiver(n) else {
            return;
        };
        if recv.kind() != "identifier" {
            return;
        }
        if node_bytes(source, recv) == param {
            any = true;
        } else {
            all = false;
        }
    });
    any && all
}

fn dot_end(source: &SourceFile, n: Node<'_>) -> Option<usize> {
    let mut cur = n.walk();
    n.children(&mut cur)
        .find(|c| {
            let b = node_bytes(source, *c);
            *b == *b"." || *b == *b"&."
        })
        .map(|d| d.end_byte())
}

pub(super) fn param_recv_range(
    source: &SourceFile,
    n: Node<'_>,
    param: &[u8],
) -> Option<(usize, usize)> {
    let recv = call_receiver(n)?;
    if recv.kind() != "identifier" || node_bytes(source, recv) != param {
        return None;
    }
    Some((recv.start_byte(), dot_end(source, n).unwrap_or(recv.end_byte())))
}
