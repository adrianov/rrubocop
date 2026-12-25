//! String context classification for Style/FormatStringToken.

use tree_sitter::Node;

use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

/// Byte range of the string contents (between quotes / heredoc body).
pub(super) fn contents_range(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize)> {
    if let Some(range) = heredoc_range(node) {
        return Some(range);
    }
    Some(quoted_range(source, node))
}

/// `heredoc_body` content span, falling back to the whole body.
fn heredoc_range(node: Node<'_>) -> Option<(usize, usize)> {
    let mut cur = node.walk();
    let body = node
        .children(&mut cur)
        .find(|c| c.kind() == "heredoc_body")?;
    let mut cur = body.walk();
    if let Some(content) = body
        .children(&mut cur)
        .find(|c| matches!(c.kind(), "heredoc_content" | "string_content"))
    {
        return Some((content.start_byte(), content.end_byte()));
    }
    Some((body.start_byte(), body.end_byte()))
}

/// Between the quote characters, or the whole node for bare words.
fn quoted_range(source: &SourceFile, node: Node<'_>) -> (usize, usize) {
    let bytes = source.as_bytes();
    let start = node.start_byte();
    let end = node.end_byte();
    if end - start >= 2 {
        let first = bytes[start];
        if first == b'"' || first == b'\'' || first == b'`' {
            return (start + 1, end - 1);
        }
    }
    (start, end)
}

pub(super) fn has_interpolation(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur).any(|c| c.kind() == "interpolation")
}

/// First argument position check for format/sprintf/printf parents.
pub(super) fn typical_context(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = enclosing_call(node) else {
        return false;
    };
    match parent.kind() {
        "call" | "command" | "command_call" => call_context(source, node, parent),
        "binary" => binary_context(node, parent),
        _ => false,
    }
}

/// String nodes sit inside an `argument_list`; hop over it to the call.
fn enclosing_call(node: Node<'_>) -> Option<Node<'_>> {
    let mut parent = node.parent();
    if parent.is_some_and(|p| p.kind() == "argument_list") {
        parent = parent.and_then(|p| p.parent());
    }
    parent
}

fn call_context(source: &SourceFile, node: Node<'_>, parent: Node<'_>) -> bool {
    let method = parent
        .child_by_field_name("method")
        .map(|m| &source.as_bytes()[m.start_byte()..m.end_byte()]);
    if matches!(method, Some(b"format") | Some(b"sprintf") | Some(b"printf")) {
        if let Some(first) = crate::cop::shared::argument_nodes(parent).first() {
            return first.id() == node.id();
        }
    }
    // `"%{x}" % { x: 1 }` parses as a `call` with a `%` selector.
    if method == Some(b"%") {
        return parent
            .child_by_field_name("receiver")
            .is_some_and(|r| r.id() == node.id());
    }
    false
}

fn binary_context(node: Node<'_>, parent: Node<'_>) -> bool {
    let mut cur = parent.walk();
    let op_is_percent = parent
        .children(&mut cur)
        .any(|c| !c.is_named() && c.kind() == "%");
    op_is_percent
        && parent
            .child_by_field_name("left")
            .is_some_and(|l| l.id() == node.id())
}

fn config_string_list(config: &CopConfig, key: &str) -> Vec<String> {
    config
        .options
        .get(key)
        .and_then(|v| v.as_sequence())
        .map(|seq| seq.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default()
}

pub(super) fn allowed_method(config: &CopConfig, name: &[u8]) -> bool {
    let name = String::from_utf8_lossy(name).into_owned();
    if config_string_list(config, "AllowedMethods")
        .iter()
        .any(|m| *m == name)
    {
        return true;
    }
    config_string_list(config, "AllowedPatterns")
        .iter()
        .any(|p| regex::Regex::new(p).is_ok_and(|re| re.is_match(&name)))
}
