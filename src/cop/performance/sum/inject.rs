//! `inject(:+)` / `reduce(:+)` detection for Performance/Sum.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, named_kids, node_bytes, node_text,
};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

use super::good_sum;
use crate::cop::performance::util::Hit;

fn plus_arg(source: &SourceFile, arg: Node<'_>) -> bool {
    if arg.kind() == "simple_symbol" && node_bytes(source, arg) == b":+" {
        return true;
    }
    arg.kind() == "block_argument"
        && named_kids(arg)
            .first()
            .is_some_and(|s| s.kind() == "simple_symbol" && node_bytes(source, *s) == b":+")
}

fn empty_array(node: Node<'_>) -> bool {
    call_receiver(node).is_some_and(|r| r.kind() == "array" && named_kids(r).is_empty())
}

fn plus_token(op: Node<'_>) -> &'static str {
    if op.kind() == "block_argument" {
        "&:+"
    } else {
        ":+"
    }
}

fn inject_bad(method: &[u8], init: &Option<String>, op: Node<'_>) -> String {
    let name = String::from_utf8_lossy(method);
    match init {
        Some(v) => format!("{name}({v}, {})", plus_token(op)),
        None => format!("{name}({})", plus_token(op)),
    }
}

fn inject_msg(node: Node<'_>, init: &Option<String>, good: &str, bad: &str) -> String {
    if init.is_none() && call_receiver(node).is_none_or(|r| r.kind() != "array") {
        format!("Use `{good}` instead of `{bad}`, unless calling `{bad}` on an empty array.")
    } else {
        format!("Use `{good}` instead of `{bad}`.")
    }
}

fn inject_parts<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(&'a [u8], Option<String>, Node<'a>)> {
    let method = call_method_name(source, node)?;
    matches!(method, b"inject" | b"reduce").then_some(())?;
    (!empty_array(node)).then_some(())?;
    inject_args(source, method, &argument_nodes(node))
}

fn inject_args<'a>(
    source: &'a SourceFile,
    method: &'a [u8],
    args: &[Node<'a>],
) -> Option<(&'a [u8], Option<String>, Node<'a>)> {
    match args {
        [op] if plus_arg(source, *op) => Some((method, None, *op)),
        [init, op] if plus_arg(source, *op) => Some((method, Some(node_text(source, *init)), *op)),
        _ => None,
    }
}

fn inject_hit(
    node: Node<'_>,
    config: &CopConfig,
    method: &[u8],
    init: Option<String>,
    op: Node<'_>,
) -> Option<Hit> {
    let start = method_node(node)?.start_byte();
    let good = good_sum(init.as_deref());
    let bad = inject_bad(method, &init, op);
    let mut hit = Hit::new(start, node.end_byte(), inject_msg(node, &init, &good, &bad));
    if init.is_some() || !config.get_bool("SafeAutoCorrect", false) {
        hit = hit.edit(start, node.end_byte(), good);
    }
    Some(hit)
}

pub(super) fn offense_inject(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    let (method, init, op) = inject_parts(source, node)?;
    if config.get_bool("OnlySumOrWithInitialValue", false) && init.is_none() {
        return None;
    }
    inject_hit(node, config, method, init, op)
}
