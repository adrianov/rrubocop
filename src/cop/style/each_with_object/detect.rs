use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, for_each_descendant, method_node, node_bytes,
};
use crate::parse::source::SourceFile;

pub(super) fn offense(source: &SourceFile, block: Node<'_>) -> Option<(usize, usize, &'static str)> {
    let call = block_call(block)?;
    let body = block.child_by_field_name("body")?;
    let method = inject_reduce(source, call)?;
    if !pair_ok(source, call, block, body) && !numblock_ok(source, call, block, body) {
        return None;
    }
    let sel = call.child_by_field_name("method")?;
    Some((sel.start_byte(), sel.end_byte(), method))
}

fn block_call(block: Node<'_>) -> Option<Node<'_>> {
    let p = block.parent()?;
    matches!(p.kind(), "call" | "command" | "command_call").then_some(p)
}

fn inject_reduce(source: &SourceFile, call: Node<'_>) -> Option<&'static str> {
    match call_method_name(source, call)? {
        b"inject" => Some("inject"),
        b"reduce" => Some("reduce"),
        _ => None,
    }
}

fn basic_literal(arg: Node<'_>) -> bool {
    matches!(
        arg.kind(),
        "integer" | "float" | "symbol" | "simple_symbol" | "true" | "false" | "nil" | "string"
    )
}

fn block_acc<'a>(source: &'a SourceFile, block: Node<'_>) -> Option<&'a [u8]> {
    let params = block.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    let ids: Vec<_> = params
        .named_children(&mut cur)
        .filter(|c| c.kind() == "identifier")
        .map(|c| node_bytes(source, c))
        .collect();
    (ids.len() == 2).then_some(ids[0])
}

fn last_stmt(body: Node<'_>) -> Option<Node<'_>> {
    if matches!(body.kind(), "begin" | "body_statement") {
        let mut cur = body.walk();
        return body.named_children(&mut cur).last();
    }
    Some(body)
}

fn assigns_acc(source: &SourceFile, n: Node<'_>, acc: &[u8]) -> bool {
    let left = match n.kind() {
        "assignment" | "operator_assignment" => n.child_by_field_name("left"),
        _ => None,
    };
    left.is_some_and(|l| l.kind() == "identifier" && node_bytes(source, l) == acc)
}

fn acc_reassigned(source: &SourceFile, body: Node<'_>, acc: &[u8]) -> bool {
    let mut hit = false;
    for_each_descendant(body, |n| {
        if assigns_acc(source, n, acc) {
            hit = true;
        }
    });
    hit
}

fn uses_it(source: &SourceFile, body: Node<'_>) -> bool {
    let mut hit = false;
    for_each_descendant(body, |n| {
        if n.kind() == "identifier"
            && node_bytes(source, n) == b"it"
            && !n
                .parent()
                .and_then(method_node)
                .is_some_and(|m| m.id() == n.id())
        {
            hit = true;
        }
    });
    hit
}

fn complex_init(call: Node<'_>) -> bool {
    argument_nodes(call)
        .first()
        .copied()
        .is_some_and(|init| !basic_literal(init))
}

fn pair_ok(source: &SourceFile, call: Node<'_>, block: Node<'_>, body: Node<'_>) -> bool {
    let Some(acc) = block_acc(source, block) else {
        return false;
    };
    let Some(ret) = last_stmt(body) else {
        return false;
    };
    node_bytes(source, ret) == acc && !acc_reassigned(source, body, acc) && complex_init(call)
}

fn numblock_ok(source: &SourceFile, call: Node<'_>, block: Node<'_>, body: Node<'_>) -> bool {
    if block.child_by_field_name("parameters").is_some() || uses_it(source, body) {
        return false;
    }
    last_stmt(body).is_some_and(|ret| node_bytes(source, ret) == b"_1") && complex_init(call)
}
