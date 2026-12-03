use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::parse::source::SourceFile;

pub(super) fn offense(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize)> {
    if call_method_name(source, node) != Some(b"require_relative") {
        return None;
    }
    let arg = argument_nodes(node).first().copied()?;
    let (content_start, content) = string_content(source, arg)?;
    let len = prefix_len(content)?;
    Some((content_start, content_start + len))
}

fn string_content<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<(usize, &'a [u8])> {
    if node.kind() != "string" {
        return None;
    }
    let mut cur = node.walk();
    let content = node
        .named_children(&mut cur)
        .find(|c| c.kind() == "string_content")?;
    Some((content.start_byte(), node_bytes(source, content)))
}

fn prefix_len(bytes: &[u8]) -> Option<usize> {
    if !bytes.starts_with(b"./") {
        return None;
    }
    let mut i = 2;
    while i < bytes.len() && bytes[i] == b'/' {
        i += 1;
    }
    Some(i)
}
