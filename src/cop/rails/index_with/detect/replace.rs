//! Build IndexWith autocorrect replacement.

use tree_sitter::Node;

use crate::cop::shared::{call_receiver, node_text};
use crate::parse::source::SourceFile;

pub(super) fn index_with_line(
    source: &SourceFile,
    send: Node<'_>,
    el: &[u8],
    val: Node<'_>,
) -> String {
    let recv = call_receiver(send);
    let recv_text = recv.map(|r| node_text(source, r)).unwrap_or_default();
    let dot = if recv.is_some() { "." } else { "" };
    let el_s = std::str::from_utf8(el).unwrap_or("el");
    let val_s = node_text(source, val);
    format!("{recv_text}{dot}index_with {{ |{el_s}| {val_s} }}")
}
