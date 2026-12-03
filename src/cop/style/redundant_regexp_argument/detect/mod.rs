mod body;

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::parse::source::SourceFile;
use body::{deterministic, preferred_string, slash_parts};

const METHODS: &[&[u8]] = &[
    b"byteindex",
    b"byterindex",
    b"gsub",
    b"gsub!",
    b"partition",
    b"rpartition",
    b"scan",
    b"split",
    b"start_with?",
    b"sub",
    b"sub!",
];

pub(super) fn offense(
    source: &SourceFile,
    node: Node<'_>,
) -> Option<(usize, usize, String, String)> {
    let method = call_method_name(source, node)?;
    if !METHODS.contains(&method) {
        return None;
    }
    let arg = argument_nodes(node).first().copied()?;
    regex_arg(source, arg)
}

fn regex_arg(
    source: &SourceFile,
    arg: Node<'_>,
) -> Option<(usize, usize, String, String)> {
    if arg.kind() != "regex" {
        return None;
    }
    let raw = node_bytes(source, arg);
    let (body, flags) = slash_parts(raw)?;
    if !flags.is_empty() || !deterministic(body) {
        return None;
    }
    let prefer = preferred_string(body);
    let current = String::from_utf8_lossy(raw);
    Some((
        arg.start_byte(),
        arg.end_byte(),
        format!("Use string `{prefer}` as argument instead of regexp `{current}`."),
        prefer,
    ))
}
