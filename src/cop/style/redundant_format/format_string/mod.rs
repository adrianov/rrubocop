//! Ruby `Kernel#format`/`sprintf` format-string model: sequence parsing and
//! rendering used by Style/RedundantFormat.
//! Mirrors lib/rubocop/cop/utils/format_string.rb semantics.

use crate::parse::source::SourceFile;
use tree_sitter::Node;

use super::has_kind;

mod parse;
mod output;
mod values;

pub(crate) use output::render;
pub(crate) use super::plain_str;
pub(crate) use parse::{parse_sequences, Seq, Value};
pub(crate) use values::{arg_value, float_parse, integer_parse, is_numeric_kind};

pub(crate) fn quote(formatted: String, str_node: Node<'_>, source: &SourceFile) -> String {
    let (start_delim, end_delim) = string_delims(source, str_node);
    let (start_delim, end_delim) = if has_kind(str_node, "interpolation") {
        match start_delim.as_str() {
            "'" => ("\"".to_string(), "\"".to_string()),
            _ => (start_delim, end_delim),
        }
    } else {
        (start_delim, end_delim)
    };
    format!("{start_delim}{formatted}{end_delim}")
}

pub(crate) fn string_delims(source: &SourceFile, node: Node<'_>) -> (String, String) {
    let bytes = source.as_bytes();
    let (first, last) = delim_children(node);
    let delim =
        |n: Node<'_>| String::from_utf8_lossy(&bytes[n.start_byte()..n.end_byte()]).into_owned();
    match (first, last) {
        (Some(f), Some(l)) => (delim(f), delim(l)),
        _ => ('"'.to_string(), '"'.to_string()),
    }
}

fn delim_children(node: Node<'_>) -> (Option<Node<'_>>, Option<Node<'_>>) {
    let mut first = None;
    let mut last = None;
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if !child.is_named() {
            if first.is_none() {
                first = Some(child);
            }
            last = Some(child);
        }
    }
    (first, last)
}
