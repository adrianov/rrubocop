use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver};
use crate::parse::source::SourceFile;

pub(super) struct Hit {
    pub start: usize,
    pub end: usize,
    pub msg: &'static str,
    pub replacement: Option<&'static str>,
}

fn eachish(name: &[u8]) -> bool {
    name == b"each" || name == b"reverse_each" || name.starts_with(b"each_")
}

pub(super) fn detect(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let method = call_method_name(source, node)?;
    let recv = call_receiver(node)?;
    if !matches!(recv.kind(), "call" | "command" | "command_call") {
        return None;
    }
    if !eachish(call_method_name(source, recv)?) {
        return None;
    }
    hit_for(method, node.child_by_field_name("method")?)
}

fn hit_for(method: &[u8], sel: Node<'_>) -> Option<Hit> {
    let (msg, replacement) = match method {
        b"each" => ("Remove redundant `each`.", None),
        b"each_with_index" => (
            "Use `with_index` to remove redundant `each`.",
            Some("with_index"),
        ),
        b"each_with_object" => (
            "Use `with_object` to remove redundant `each`.",
            Some("with_object"),
        ),
        _ => return None,
    };
    Some(Hit {
        start: sel.start_byte(),
        end: sel.end_byte(),
        msg,
        replacement,
    })
}

pub(super) fn remove_dot_each(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize)> {
    let sel = node.child_by_field_name("method")?;
    let bytes = source.as_bytes();
    let mut start = sel.start_byte();
    if start > 0 && bytes[start - 1] == b'.' {
        start -= 1;
    }
    Some((start, sel.end_byte()))
}
