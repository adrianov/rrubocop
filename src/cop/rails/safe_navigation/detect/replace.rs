//! Autocorrect replacement for try / try!.

use tree_sitter::Node;

use super::args::{block_pass_sym, sym_name};
use crate::cop::shared::{call_receiver, node_bytes, node_text};
use crate::parse::source::SourceFile;

fn setter_method(method: &str) -> bool {
    let bytes = method.as_bytes();
    bytes.len() > 1
        && bytes.last() == Some(&b'=')
        && bytes[..bytes.len() - 1]
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || *b == b'_')
}

fn call_repl(method: &str, params: &[String]) -> String {
    if setter_method(method) {
        let name = &method[..method.len() - 1];
        return format!("&.{name} = {}", params.join(", "));
    }
    if params.is_empty() {
        format!("&.{method}")
    } else {
        format!("&.{method}({})", params.join(", "))
    }
}

fn arg_texts(source: &SourceFile, args: &[Node<'_>]) -> Vec<String> {
    args.iter()
        .skip(1)
        .map(|a| node_text(source, *a))
        .collect()
}

pub(super) fn replacement(source: &SourceFile, args: &[Node<'_>]) -> Option<String> {
    let first = args.first().copied()?;
    if let Some(method) = block_pass_sym(source, first) {
        return Some(format!("&.{method}"));
    }
    Some(call_repl(&sym_name(source, first)?, &arg_texts(source, args)))
}

fn dot_start(source: &SourceFile, node: Node<'_>) -> usize {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| {
            let b = node_bytes(source, *c);
            *b == *b"." || *b == *b"&."
        })
        .map(|c| c.start_byte())
        .unwrap_or(node.start_byte())
}

pub(super) fn replace_range(
    source: &SourceFile,
    node: Node<'_>,
    repl: String,
) -> (usize, String) {
    if call_receiver(node).is_some() {
        (dot_start(source, node), repl)
    } else {
        (node.start_byte(), format!("self{repl}"))
    }
}
