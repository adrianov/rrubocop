//! Offset/suffix shape assembly for RandomWithOffset.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

use super::probe::{int_value, rand_arg_bounds, rand_call, rand_prefix};

pub(super) struct Shape {
    pub(super) prefix: String,
    pub(super) lo: i128,
    pub(super) hi: i128,
}

fn pulled_shape(prefix: String, op: &[u8], offset: i128, lo: i128, hi: i128) -> Shape {
    if op == b"+" {
        Shape {
            prefix,
            lo: offset + lo,
            hi: offset + hi,
        }
    } else {
        Shape {
            prefix,
            lo: offset - hi,
            hi: offset - lo,
        }
    }
}

fn shifted_shape(prefix: String, op: &[u8], offset: i128, lo: i128, hi: i128) -> Shape {
    if op == b"+" {
        Shape {
            prefix,
            lo: lo + offset,
            hi: hi + offset,
        }
    } else {
        Shape {
            prefix,
            lo: lo - offset,
            hi: hi - offset,
        }
    }
}

/// `1 + rand(6)` — integer on the left of the offset.
fn int_prefixed_shape(source: &SourceFile, node: Node<'_>, op: &[u8]) -> Option<Shape> {
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    if int_value(source, left).is_some() && right.kind() == "call" && rand_call(source, right) {
        let offset = int_value(source, left)?;
        let prefix = rand_prefix(source, right);
        let (lo, hi) = rand_arg_bounds(source, right)?;
        return Some(pulled_shape(prefix, op, offset, lo, hi));
    }
    None
}

/// `rand(6) + 1` — integer on the right of the offset.
fn rand_prefixed_shape(source: &SourceFile, node: Node<'_>, op: &[u8]) -> Option<Shape> {
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    if left.kind() == "call" && rand_call(source, left) && int_value(source, right).is_some() {
        let offset = int_value(source, right)?;
        let prefix = rand_prefix(source, left);
        let (lo, hi) = rand_arg_bounds(source, left)?;
        return Some(shifted_shape(prefix, op, offset, lo, hi));
    }
    None
}

pub(super) fn offset_shape(source: &SourceFile, node: Node<'_>) -> Option<Shape> {
    let op = node_bytes(source, node.child_by_field_name("operator")?);
    if op != b"+" && op != b"-" {
        return None;
    }
    // `1 + rand(6)` — integer prefix; else `rand(6) + 1`
    int_prefixed_shape(source, node, op).or_else(|| rand_prefixed_shape(source, node, op))
}

/// `rand(6).succ` / `.pred` / `.next`
pub(super) fn modified_shape(source: &SourceFile, node: Node<'_>) -> Option<Shape> {
    if !matches!(node.kind(), "call") {
        return None;
    }
    let name = call_method_name(source, node)?;
    let delta = match name {
        b"succ" | b"next" => 1,
        b"pred" => -1,
        _ => return None,
    };
    let recv = call_receiver(node)?;
    if !rand_call(source, recv) {
        return None;
    }
    let prefix = rand_prefix(source, recv);
    let (lo, hi) = rand_arg_bounds(source, recv)?;
    Some(Shape {
        prefix,
        lo: lo + delta,
        hi: hi + delta,
    })
}
