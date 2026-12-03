use tree_sitter::Node;

use super::cmp::{length_call, non_polymorphic, Hit};
use crate::cop::shared::{call_method_name, call_receiver, node_text};
use crate::parse::source::SourceFile;

pub(super) fn detect_zero_pred(source: &SourceFile, call: Node<'_>) -> Option<Hit> {
    if call_method_name(source, call) != Some(b"zero?") {
        return None;
    }
    let length = length_call(source, call_receiver(call)?)?;
    if non_polymorphic(source, length) {
        return None;
    }
    zero_pred_hit(source, call, length)
}

fn zero_pred_hit(source: &SourceFile, call: Node<'_>, length: Node<'_>) -> Option<Hit> {
    let meth = length.child_by_field_name("method")?;
    let current = node_text(source, call);
    let off = meth.start_byte() - call.start_byte();
    Some(Hit {
        start: meth.start_byte(),
        end: call.end_byte(),
        current: current[off..].to_string(),
        replacement: "empty?".to_string(),
        zero: true,
    })
}
