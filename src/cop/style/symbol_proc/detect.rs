//! Match a block that is only `arg.method` (RuboCop SymbolProc pattern).

use tree_sitter::Node;

use crate::cop::shared::{
    call_method_name, call_receiver, call_safe_navigation, named_kids, node_bytes,
};
use crate::parse::source::SourceFile;

fn call_has_args(call: Node<'_>) -> bool {
    call.child_by_field_name("arguments").is_some_and(|a| {
        let mut cur = a.walk();
        a.named_children(&mut cur).next().is_some()
    })
}

fn call_has_block(call: Node<'_>) -> bool {
    let mut cur = call.walk();
    call.named_children(&mut cur)
        .any(|c| matches!(c.kind(), "block" | "do_block"))
}

fn block_dispatch(block: Node<'_>) -> Option<Node<'_>> {
    let parent = block.parent()?;
    matches!(parent.kind(), "call" | "command" | "command_call").then_some(parent)
}

fn sole_call(body: Node<'_>) -> Option<Node<'_>> {
    match body.kind() {
        "call" | "command" | "command_call" => Some(body),
        _ => {
            let kids = named_kids(body);
            (kids.len() == 1 && matches!(kids[0].kind(), "call" | "command" | "command_call"))
                .then(|| kids[0])
        }
    }
}

fn receiver_is_block_arg(source: &SourceFile, block: Node<'_>, recv: Node<'_>) -> bool {
    if recv.kind() != "identifier" {
        return false;
    }
    let name = node_bytes(source, recv);
    if let Some(params) = block.child_by_field_name("parameters") {
        let kids = named_kids(params);
        return kids.len() == 1
            && kids[0].kind() == "identifier"
            && node_bytes(source, kids[0]) == name
            && !node_bytes(source, params).contains(&b',');
    }
    matches!(name, b"_1" | b"it")
}

pub(super) fn match_symbol_proc<'a>(
    source: &'a SourceFile,
    block: Node<'a>,
) -> Option<(Node<'a>, &'a [u8])> {
    let dispatch = block_dispatch(block)?;
    let call = sole_call(block.child_by_field_name("body")?)?;
    let method = call_method_name(source, call)?;
    // RuboCop's pattern uses `send`, not `csend` (`&.`).
    if call_has_args(call) || call_has_block(call) || call_safe_navigation(call) {
        return None;
    }
    let recv = call_receiver(call)?;
    receiver_is_block_arg(source, block, recv).then_some((dispatch, method))
}
