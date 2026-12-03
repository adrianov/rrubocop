use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

pub(super) fn cmp_side<'a>(source: &'a SourceFile, cond: Node<'a>) -> Option<(Node<'a>, &'a [u8], Node<'a>)> {
    if cond.kind() == "binary" {
        return binary_side(source, cond);
    }
    call_side(source, cond)
}

fn binary_side<'a>(source: &'a SourceFile, cond: Node<'a>) -> Option<(Node<'a>, &'a [u8], Node<'a>)> {
    let mut cur = cond.walk();
    let op = cond.children(&mut cur).find(|c| !c.is_named())?;
    Some((
        cond.child_by_field_name("left")?,
        node_bytes(source, op),
        cond.child_by_field_name("right")?,
    ))
}

fn call_side<'a>(source: &'a SourceFile, cond: Node<'a>) -> Option<(Node<'a>, &'a [u8], Node<'a>)> {
    let m = call_method_name(source, cond)?;
    let recv = call_receiver(cond)?;
    let arg = argument_nodes(cond).first().copied()?;
    match m {
        b"<" => Some((recv, b"<", arg)),
        b">" => Some((arg, b">", recv)),
        _ => None,
    }
}