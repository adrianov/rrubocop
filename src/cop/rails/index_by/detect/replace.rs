//! Build IndexBy autocorrect replacement.

use tree_sitter::Node;

use crate::cop::shared::{call_receiver, node_bytes, node_text};
use crate::parse::source::SourceFile;

fn call_dot(source: &SourceFile, send: Node<'_>) -> &'static str {
    let recv = call_receiver(send);
    if recv.is_some_and(|_| {
        let mut cur = send.walk();
        send.children(&mut cur)
            .any(|c| node_bytes(source, c) == b"&.")
    }) {
        "&."
    } else if recv.is_some() {
        "."
    } else {
        ""
    }
}

pub(super) fn index_by_line(
    source: &SourceFile,
    send: Node<'_>,
    block: Node<'_>,
    el: &[u8],
    key: Node<'_>,
) -> String {
    let recv_text = call_receiver(send)
        .map(|r| node_text(source, r))
        .unwrap_or_default();
    let el_s = std::str::from_utf8(el).unwrap_or("el");
    let key_s = node_text(source, key);
    let brace = if block.kind() == "do_block" {
        format!(" do |{el_s}|\n  {key_s}\nend")
    } else {
        format!(" {{ |{el_s}| {key_s} }}")
    };
    format!("{recv_text}{}index_by{brace}", call_dot(source, send))
}
