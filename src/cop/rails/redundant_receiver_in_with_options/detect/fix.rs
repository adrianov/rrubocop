//! Autocorrect hits for redundant with_options receivers.

use tree_sitter::Node;

use super::super::super::util::Hit;
use super::body::param_recv_range;
use crate::parse::source::SourceFile;

pub(super) fn recv_hits(
    source: &SourceFile,
    body: Node<'_>,
    param: &[u8],
    msg: &str,
) -> Vec<Hit> {
    let mut out = Vec::new();
    crate::cop::shared::for_each_descendant(body, |n| {
        if !matches!(n.kind(), "call" | "command" | "command_call") {
            return;
        }
        if let Some((start, end)) = param_recv_range(source, n, param) {
            out.push(Hit::new(start, end, msg.to_string()).edit(start, end, ""));
        }
    });
    out
}

pub(super) fn param_span(source: &SourceFile, params: Node<'_>) -> (usize, usize) {
    let mut start = params.start_byte();
    let mut end = params.end_byte();
    let bytes = source.as_bytes();
    if start > 0 && bytes[start - 1] == b'|' {
        start -= 1;
    }
    if end < bytes.len() && bytes[end] == b'|' {
        end += 1;
    }
    while end < bytes.len() && bytes[end] == b' ' {
        end += 1;
    }
    (start, end)
}
