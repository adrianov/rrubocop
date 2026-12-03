mod lit;
mod parse;

use tree_sitter::Node;

use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;
use lit::{exact_literal, ruby_single_quoted, slash_body, slash_flags};
use parse::{from_binary, from_call, regex_interpolation};

pub(super) fn detect(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let (recv, method, regex) = from_call(source, node).or_else(|| from_binary(source, node))?;
    prefer(source, recv, method, regex)
}

fn prefer(
    source: &SourceFile,
    recv: Node<'_>,
    method: &[u8],
    regex: Node<'_>,
) -> Option<String> {
    if regex.kind() != "regex" || regex_interpolation(regex) {
        return None;
    }
    let raw = crate::cop::shared::node_bytes(source, regex);
    if !slash_flags(raw).is_empty() {
        return None;
    }
    let text = exact_literal(slash_body(raw)?)?;
    let cmp = if method == b"!~" { "!=" } else { "==" };
    Some(format!(
        "{} {cmp} {}",
        node_text(source, recv),
        ruby_single_quoted(&text)
    ))
}
