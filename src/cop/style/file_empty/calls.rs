use tree_sitter::Node;

use super::util::{file_class, path_arg, read_chain, size_chain, Hit};
use crate::cop::shared::{call_method_name, call_receiver};
use crate::parse::source::SourceFile;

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
