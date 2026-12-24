//! `map { ... }.sum` / `map(&:x).sum` detection for Performance/Sum.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_text,
};
use crate::parse::source::SourceFile;

use super::good_sum;
use crate::cop::performance::util::{block_of, Hit};

fn map_call(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(call_method_name(source, node), Some(b"map" | b"collect"))
        && (block_of(node).is_some() || block_pass(node))
}

fn block_pass(node: Node<'_>) -> bool {
    matches!(argument_nodes(node).as_slice(), [a] if a.kind() == "block_argument")
}

fn bare_sum(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"sum")
        && block_of(node).is_none()
        && !block_pass(node)
}

fn map_suffix(source: &SourceFile, map: Node<'_>) -> Option<String> {
    if let Some(block) = block_of(map) {
        return Some(node_text(source, block));
    }
    argument_nodes(map).first().map(|a| node_text(source, *a))
}

fn good_map_sum(source: &SourceFile, sum: Node<'_>, map: Node<'_>) -> Option<String> {
    let init = argument_nodes(sum).first().map(|a| node_text(source, *a));
    Some(append_map(good_sum(init.as_deref()), &map_suffix(source, map)?))
}

fn append_map(mut good: String, suffix: &str) -> String {
    if suffix.starts_with('&') {
        append_block_pass(&mut good, suffix);
    } else {
        good.push(' ');
        good.push_str(suffix);
    }
    good
}

fn append_block_pass(good: &mut String, suffix: &str) {
    if good == "sum" {
        good.push_str(&format!("({suffix})"));
    } else {
        good.pop();
        good.push_str(&format!(", {suffix})"));
    }
}

pub(super) fn offense_map(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    bare_sum(source, node).then_some(())?;
    let map = call_receiver(node).filter(|r| map_call(source, *r))?;
    map_hit(source, node, map)
}

fn map_hit(source: &SourceFile, node: Node<'_>, map: Node<'_>) -> Option<Hit> {
    let start = method_node(map)?.start_byte();
    let good = good_map_sum(source, node, map)?;
    let method = String::from_utf8_lossy(call_method_name(source, map)?);
    let msg = format!("Use `{good}` instead of `{method} {{ ... }}.sum`.");
    Some(Hit::new(start, node.end_byte(), msg).edit(start, node.end_byte(), good))
}
