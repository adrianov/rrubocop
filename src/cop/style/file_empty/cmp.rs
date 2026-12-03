use tree_sitter::Node;

use super::helpers::{
    binary_op, cmp_bang, empty_str, int_zero, read_chain, size_chain, unwrap_bang, Hit,
};
use crate::parse::source::SourceFile;

pub(super) fn hit_size_cmp(source: &SourceFile, bin: Node<'_>) -> Option<Hit> {
    let op = binary_op(source, bin)?;
    if !size_op_ok(op) || !int_zero(source, bin.child_by_field_name("right")?) {
        return None;
    }
    let (left, negated) = unwrap_bang(bin.child_by_field_name("left")?);
    let (class, arg) = size_chain(source, left)?;
    Some(hit(bin, class, arg, cmp_bang(op, negated)))
}

pub(super) fn hit_read_cmp(source: &SourceFile, bin: Node<'_>) -> Option<Hit> {
    let op = binary_op(source, bin)?;
    if !read_op_ok(op) || !empty_str(bin.child_by_field_name("right")?) {
        return None;
    }
    let (left, negated) = unwrap_bang(bin.child_by_field_name("left")?);
    let (class, arg) = read_chain(source, left)?;
    Some(hit(bin, class, arg, cmp_bang(op, negated)))
}

fn size_op_ok(op: &[u8]) -> bool {
    matches!(op, b"==" | b">=" | b"!=")
}

fn read_op_ok(op: &[u8]) -> bool {
    matches!(op, b"==" | b"!=")
}

fn hit(bin: Node<'_>, class: String, arg: String, bang: bool) -> Hit {
    Hit {
        start: bin.start_byte(),
        end: bin.end_byte(),
        class,
        arg,
        bang,
    }
}
