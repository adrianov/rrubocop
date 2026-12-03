use tree_sitter::Node;

use super::{mk_hit, Hit};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, node_text};
use crate::parse::source::SourceFile;

pub(super) fn offense(source: &SourceFile, block: Node<'_>) -> Option<Hit> {
    let call = block.parent()?;
    let m = call_method_name(source, call)?;
    if m != b"any?" && m != b"none?" {
        return None;
    }
    let stmt = member_stmt(source, block)?;
    let recv = call_receiver(call)?;
    let other = call_receiver(stmt)?;
    let mut hit = mk_hit(source, call, recv, other, m == b"any?")?;
    hit.existing = node_text(source, call);
    Some(hit)
}

fn member_stmt<'a>(source: &SourceFile, block: Node<'a>) -> Option<Node<'a>> {
    let param = block_param(source, block)?;
    let stmt = block_stmt(block)?;
    if call_method_name(source, stmt) != Some(b"member?") {
        return None;
    }
    let arg = *argument_nodes(stmt).first()?;
    (arg.kind() == "identifier" && node_bytes(source, arg) == param).then_some(stmt)
}

fn block_param<'a>(source: &'a SourceFile, block: Node<'_>) -> Option<&'a [u8]> {
    let params = block.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    let id = params.named_children(&mut cur).find(|c| c.kind() == "identifier")?;
    Some(node_bytes(source, id))
}

fn block_stmt<'a>(block: Node<'a>) -> Option<Node<'a>> {
    let body = block.child_by_field_name("body")?;
    if matches!(body.kind(), "body_statement" | "block_body") {
        let mut cur = body.walk();
        return body.named_children(&mut cur).next();
    }
    Some(body)
}