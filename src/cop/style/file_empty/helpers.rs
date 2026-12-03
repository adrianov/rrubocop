use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_bytes, node_text,
};
use crate::parse::source::SourceFile;

pub(super) struct Hit {
    pub start: usize,
    pub end: usize,
    pub class: String,
    pub arg: String,
    pub bang: bool,
}

pub(super) fn replacement(hit: &Hit) -> String {
    let pref = if hit.bang { "!" } else { "" };
    format!("{pref}{}.empty?({})", hit.class, hit.arg)
}

pub(super) fn message(hit: &Hit) -> String {
    let pref = if hit.bang { "!" } else { "" };
    format!("Use `{pref}{}.empty?({})` instead.", hit.class, hit.arg)
}

pub(super) fn file_class(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    let n = if node.kind() == "scope_resolution" {
        node.child_by_field_name("name")?
    } else {
        node
    };
    if is_const_named(source, n, b"File") {
        Some("File")
    } else if is_const_named(source, n, b"FileTest") {
        Some("FileTest")
    } else {
        None
    }
}

pub(super) fn path_arg(source: &SourceFile, call: Node<'_>) -> Option<String> {
    let recv = call_receiver(call)?;
    file_class(source, recv)?;
    let args = argument_nodes(call);
    let arg = *args.first()?;
    (args.len() == 1).then(|| node_text(source, arg))
}

pub(super) fn int_zero(source: &SourceFile, n: Node<'_>) -> bool {
    n.kind() == "integer" && node_bytes(source, n) == b"0"
}

pub(super) fn empty_str(n: Node<'_>) -> bool {
    n.kind() == "string" && n.end_byte().saturating_sub(n.start_byte()) <= 2
}

pub(super) fn unary_bang(n: Node<'_>) -> bool {
    n.kind() == "unary" || n.kind() == "not"
}

pub(super) fn binary_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    if node.kind() != "binary" {
        return None;
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

pub(super) fn size_chain(source: &SourceFile, call: Node<'_>) -> Option<(String, String)> {
    if call_method_name(source, call) != Some(b"size") {
        return None;
    }
    Some((
        file_class(source, call_receiver(call)?)?.to_string(),
        path_arg(source, call)?,
    ))
}

pub(super) fn read_chain(source: &SourceFile, call: Node<'_>) -> Option<(String, String)> {
    let m = call_method_name(source, call)?;
    if m != b"read" && m != b"binread" {
        return None;
    }
    Some((
        file_class(source, call_receiver(call)?)?.to_string(),
        path_arg(source, call)?,
    ))
}

pub(super) fn unwrap_bang(mut left: Node<'_>) -> (Node<'_>, bool) {
    if !unary_bang(left) {
        return (left, false);
    }
    let mut cur = left.walk();
    left = left.named_children(&mut cur).next().unwrap_or(left);
    (left, true)
}

pub(super) fn cmp_bang(op: &[u8], negated: bool) -> bool {
    match op {
        b">=" | b"!=" => !negated,
        b"==" => negated,
        _ => false,
    }
}

pub(super) fn hit_zero(source: &SourceFile, call: Node<'_>) -> Option<Hit> {
    if call_method_name(source, call) != Some(b"zero?") {
        return None;
    }
    Some(Hit {
        start: call.start_byte(),
        end: call.end_byte(),
        class: file_class(source, call_receiver(call)?)?.to_string(),
        arg: path_arg(source, call)?,
        bang: false,
    })
}

pub(super) fn hit_size_zero(source: &SourceFile, call: Node<'_>) -> Option<Hit> {
    if call_method_name(source, call) != Some(b"zero?") {
        return None;
    }
    let (class, arg) = size_chain(source, call_receiver(call)?)?;
    Some(Hit {
        start: call.start_byte(),
        end: call.end_byte(),
        class,
        arg,
        bang: false,
    })
}

pub(super) fn hit_read_empty(source: &SourceFile, call: Node<'_>) -> Option<Hit> {
    if call_method_name(source, call) != Some(b"empty?") {
        return None;
    }
    let (class, arg) = read_chain(source, call_receiver(call)?)?;
    Some(Hit {
        start: call.start_byte(),
        end: call.end_byte(),
        class,
        arg,
        bang: false,
    })
}
