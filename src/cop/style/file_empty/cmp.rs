use tree_sitter::Node;

use super::util::{
    binary_op, cmp_bang, empty_str, int_zero, read_chain, size_chain, unwrap_bang, Hit,
};
use crate::parse::source::SourceFile;

fn cmp_hit(
    source: &SourceFile,
    bin: Node<'_>,
    left: Node<'_>,
    bang: bool,
    chain: fn(&SourceFile, Node<'_>) -> Option<(String, String)>,
) -> Option<Hit> {
    let (class, arg) = chain(source, left)?;
    Some(Hit {
        start: bin.start_byte(),
        end: bin.end_byte(),
        class,
        arg,
        bang,
    })
}

pub(super) fn hit_size_cmp(source: &SourceFile, bin: Node<'_>) -> Option<Hit> {
    let op = binary_op(source, bin)?;
    if op != b"==" && op != b">=" && op != b"!=" {
        return None;
    }
    if !int_zero(source, bin.child_by_field_name("right")?) {
        return None;
    }
    let (left, negated) = unwrap_bang(bin.child_by_field_name("left")?)?;
    cmp_hit(source, bin, left, cmp_bang(op, negated), size_chain)
}

pub(super) fn hit_read_cmp(source: &SourceFile, bin: Node<'_>) -> Option<Hit> {
    let op = binary_op(source, bin)?;
    if op != b"==" && op != b"!=" {
        return None;
    }
    if !empty_str(bin.child_by_field_name("right")?) {
        return None;
    }
    let (left, negated) = unwrap_bang(bin.child_by_field_name("left")?)?;
    cmp_hit(source, bin, left, cmp_bang(op, negated), read_chain)
}
