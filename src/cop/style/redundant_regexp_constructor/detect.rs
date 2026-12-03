use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_text,
};
use crate::parse::source::SourceFile;

pub(super) fn offense(source: &SourceFile, node: Node<'_>) -> Option<(usize, String, String)> {
    let method = ctor_method(source, node)?;
    let recv = call_receiver(node)?;
    if !is_const_named(source, recv, b"Regexp") {
        return None;
    }
    let arg = single_regex_arg(node)?;
    Some((
        recv.start_byte(),
        format!("Remove the redundant `Regexp.{method}`."),
        node_text(source, arg),
    ))
}

fn ctor_method(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    match call_method_name(source, node)? {
        b"new" => Some("new"),
        b"compile" => Some("compile"),
        _ => None,
    }
}

fn single_regex_arg(node: Node<'_>) -> Option<Node<'_>> {
    let args = argument_nodes(node);
    let arg = args.first().copied()?;
    (args.len() == 1 && arg.kind() == "regex").then_some(arg)
}
