//! Shared helpers for RSpec cops (tree-sitter).

mod top_level;

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

pub use top_level::{
    inside_spec_group, is_top_level_group, node_in_top_level_group, top_level_groups,
};

pub const RSPEC_INCLUDE: &[&str] = &["**/*_spec.rb", "**/spec/**/*"];

const EXAMPLES: &[&[u8]] = &[
    b"it",
    b"specify",
    b"example",
    b"its",
    b"focus",
    b"fexample",
    b"fit",
    b"fspecify",
    b"skip",
    b"xexample",
    b"xit",
    b"xspecify",
    b"pending",
];

const EXAMPLE_GROUPS: &[&[u8]] = &[
    b"describe",
    b"context",
    b"feature",
    b"example_group",
    b"fdescribe",
    b"fcontext",
    b"ffeature",
    b"xdescribe",
    b"xcontext",
    b"xfeature",
];

const SHARED_GROUPS: &[&[u8]] = &[
    b"shared_examples",
    b"shared_context",
    b"shared_examples_for",
];

const LETS: &[&[u8]] = &[b"let", b"let!", b"subject", b"subject!"];

/// Example / group / shared / hook methods that accept RSpec metadata.
pub const METADATA_CALLS: &[&[u8]] = &[
    b"it",
    b"specify",
    b"example",
    b"its",
    b"focus",
    b"fexample",
    b"fit",
    b"fspecify",
    b"skip",
    b"xexample",
    b"xit",
    b"xspecify",
    b"pending",
    b"describe",
    b"context",
    b"feature",
    b"example_group",
    b"fdescribe",
    b"fcontext",
    b"ffeature",
    b"xdescribe",
    b"xcontext",
    b"xfeature",
    b"shared_examples",
    b"shared_context",
    b"shared_examples_for",
    b"prepend_before",
    b"before",
    b"append_before",
    b"around",
    b"prepend_after",
    b"after",
    b"append_after",
];

pub fn is_example(name: &[u8]) -> bool {
    EXAMPLES.iter().any(|&e| e == name)
}

pub fn is_example_group(name: &[u8]) -> bool {
    EXAMPLE_GROUPS.iter().any(|&e| e == name)
}

pub fn is_group(name: &[u8]) -> bool {
    is_example_group(name) || SHARED_GROUPS.iter().any(|&e| e == name)
}

pub fn is_metadata_host(name: &[u8]) -> bool {
    METADATA_CALLS.iter().any(|&m| m == name)
}

pub fn is_let_helper(name: &[u8]) -> bool {
    LETS.iter().any(|&e| e == name)
}

pub fn bare_rspec_call<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let name = call_method_name(source, node)?;
    if let Some(recv) = call_receiver(node) {
        if !(recv.kind() == "constant" && node_bytes(source, recv) == b"RSpec") {
            return None;
        }
    }
    Some(name)
}

pub fn call_block(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| matches!(c.kind(), "do_block" | "block"))
}

pub fn block_body(block: Node<'_>) -> Option<Node<'_>> {
    block.child_by_field_name("body")
}

fn line_is_code(bytes: &[u8], line_no: usize, source: &SourceFile) -> bool {
    let Some(ls) = source.line_start(line_no) else {
        return false;
    };
    let trimmed = trim_ws(&bytes[ls..source.line_start(line_no + 1).unwrap_or(bytes.len())]);
    !trimmed.is_empty() && trimmed[0] != b'#'
}

/// Count non-blank, non-comment source lines covered by `node`.
pub fn code_lines(source: &SourceFile, node: Node<'_>) -> usize {
    let bytes = source.as_bytes();
    let (start, end) = (node.start_byte(), node.end_byte());
    if start >= end || end > bytes.len() {
        return 0;
    }
    let (lo, _) = source.offset_to_line_col(start);
    let (hi, _) = source.offset_to_line_col(end.saturating_sub(1));
    (lo..=hi)
        .filter(|&n| line_is_code(bytes, n, source))
        .count()
}

fn trim_ws(line: &[u8]) -> &[u8] {
    let s = line
        .iter()
        .position(|&b| !matches!(b, b' ' | b'\t' | b'\r'))
        .unwrap_or(line.len());
    &line[s..line
        .iter()
        .rposition(|&b| !matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
        .map_or(s, |i| i + 1)]
}

fn unquote(b: &[u8]) -> &[u8] {
    let inner = b
        .strip_prefix(b"'")
        .or_else(|| b.strip_prefix(b"\""))
        .unwrap_or(b);
    inner
        .strip_suffix(b"'")
        .or_else(|| inner.strip_suffix(b"\""))
        .unwrap_or(inner)
}

/// First symbol / string arg of a call (let(:name), subject(:name), …).
pub fn first_sym_arg<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let first = crate::cop::shared::argument_nodes(node)
        .into_iter()
        .next()?;
    match first.kind() {
        "simple_symbol" | "symbol" => {
            let b = node_bytes(source, first);
            Some(b.strip_prefix(b":").unwrap_or(b))
        }
        "string" => Some(unquote(node_bytes(source, first))),
        _ => None,
    }
}

/// Inner text of a plain string/heredoc-ish arg (`'foo'` → `foo`).
pub fn string_lit_text<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a str> {
    if !matches!(node.kind(), "string" | "raw_string") {
        return None;
    }
    std::str::from_utf8(unquote(node_bytes(source, node))).ok()
}

/// End byte of a call/command excluding its block (RuboCop send location).
pub fn call_without_block_end(node: Node<'_>) -> usize {
    call_block(node)
        .map(|b| b.start_byte())
        .unwrap_or_else(|| node.end_byte())
}
