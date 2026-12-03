use tree_sitter::Node;

use crate::cop::shared::{
    call_method_name, call_receiver, is_const_named, node_bytes, node_text,
};
use crate::parse::source::SourceFile;

pub(crate) struct Hit {
    pub start: usize,
    pub end: usize,
    pub current: String,
    pub replacement: String,
    pub zero: bool,
}

pub(super) fn detect_cmp(source: &SourceFile, bin: Node<'_>) -> Option<Hit> {
    let (length, zero) = cmp_sides(source, bin)?;
    if non_polymorphic(source, length) {
        return None;
    }
    Some(Hit {
        start: bin.start_byte(),
        end: bin.end_byte(),
        current: node_text(source, bin),
        replacement: recv_dot_empty(source, length, zero)?,
        zero,
    })
}

fn cmp_sides<'a>(source: &'a SourceFile, bin: Node<'a>) -> Option<(Node<'a>, bool)> {
    let op = binary_op(source, bin)?;
    let left = bin.child_by_field_name("left")?;
    let right = bin.child_by_field_name("right")?;
    zero_side(source, op, left, right).or_else(|| nonzero_side(source, op, left, right))
}

fn zero_side<'a>(
    source: &'a SourceFile,
    op: &[u8],
    left: Node<'a>,
    right: Node<'a>,
) -> Option<(Node<'a>, bool)> {
    match (op, int_val(source, left), int_val(source, right)) {
        (b"==", _, Some(0)) => Some((length_call(source, left)?, true)),
        (b"==", Some(0), _) => Some((length_call(source, right)?, true)),
        (b"<", _, Some(1)) => Some((length_call(source, left)?, true)),
        (b">", Some(1), _) => Some((length_call(source, right)?, true)),
        _ => None,
    }
}

fn nonzero_side<'a>(
    source: &'a SourceFile,
    op: &[u8],
    left: Node<'a>,
    right: Node<'a>,
) -> Option<(Node<'a>, bool)> {
    match (op, int_val(source, left), int_val(source, right)) {
        (b">" | b"!=", _, Some(0)) => Some((length_call(source, left)?, false)),
        (b"<" | b"!=", Some(0), _) => Some((length_call(source, right)?, false)),
        _ => None,
    }
}

fn binary_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

fn int_val(source: &SourceFile, node: Node<'_>) -> Option<i64> {
    if node.kind() != "integer" {
        return None;
    }
    std::str::from_utf8(node_bytes(source, node))
        .ok()?
        .parse()
        .ok()
}

pub(super) fn length_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let m = call_method_name(source, node)?;
    (m == b"length" || m == b"size").then_some(node)
}

pub(super) fn non_polymorphic(source: &SourceFile, length: Node<'_>) -> bool {
    let Some(recv) = call_receiver(length) else {
        return false;
    };
    if !matches!(recv.kind(), "call" | "command" | "command_call") {
        return false;
    }
    let Some(inner) = call_receiver(recv) else {
        return false;
    };
    is_const_named(source, inner, b"File")
        || is_const_named(source, inner, b"Tempfile")
        || is_const_named(source, inner, b"StringIO")
}

fn recv_dot_empty(source: &SourceFile, length: Node<'_>, zero: bool) -> Option<String> {
    let recv = call_receiver(length)?;
    let meth = length.child_by_field_name("method")?;
    let between = &source.as_bytes()[recv.end_byte()..meth.start_byte()];
    let dot = if between == b"." || between == b"&." {
        std::str::from_utf8(between).unwrap_or(".")
    } else {
        "."
    };
    let recv_txt = node_text(source, recv);
    Some(if zero {
        format!("{recv_txt}{dot}empty?")
    } else {
        format!("!{recv_txt}{dot}empty?")
    })
}
