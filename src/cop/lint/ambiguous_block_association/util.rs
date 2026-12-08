//! Shared AST / allowlist helpers for Lint/AmbiguousBlockAssociation.

use regex::Regex;
use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, node_bytes, node_text,
};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) fn is_call(node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command" | "command_call")
}

pub(super) fn parenthesized(node: Node<'_>, source: &SourceFile) -> bool {
    node.child_by_field_name("arguments")
        .is_some_and(|a| node_bytes(source, a).starts_with(b"("))
}

pub(super) fn attached_block(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .find(|c| matches!(c.kind(), "block" | "do_block"))
}

pub(super) fn send_without_block(source: &SourceFile, call: Node<'_>) -> String {
    let full = node_text(source, call);
    match attached_block(call) {
        Some(b) => full[..b.start_byte() - call.start_byte()]
            .trim_end()
            .to_string(),
        None => full,
    }
}

fn lambda_or_proc(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() == "lambda" {
        return true;
    }
    if !is_call(node) {
        return false;
    }
    match call_method_name(source, node) {
        Some(b"lambda" | b"proc") => true,
        Some(b"new") => {
            call_receiver(node).is_some_and(|r| matches!(node_text(source, r).trim(), "Proc" | "::Proc"))
        }
        _ => false,
    }
}

fn operator_or_assign(name: &[u8]) -> bool {
    matches!(
        name,
        b"+" | b"-"
            | b"*"
            | b"/"
            | b"%"
            | b"**"
            | b"|"
            | b"&"
            | b"^"
            | b"<<"
            | b">>"
            | b"=="
            | b"!="
            | b"==="
            | b"<=>"
            | b"<"
            | b"<="
            | b">"
            | b">="
            | b"=~"
            | b"!~"
            | b"[]"
            | b"[]="
            | b"!"
            | b"~"
    ) || (name.ends_with(b"=") && !matches!(name, b"!=" | b"==" | b"===" | b"<=" | b">="))
}

fn listed(config: &CopConfig, key: &str, name: &[u8]) -> bool {
    config
        .options
        .get(key)
        .and_then(|v| v.as_sequence())
        .is_some_and(|seq| {
            seq.iter()
                .any(|v| v.as_str().is_some_and(|s| s.as_bytes() == name))
        })
}

fn pattern_hit(config: &CopConfig, text: &str) -> bool {
    config
        .options
        .get("AllowedPatterns")
        .and_then(|v| v.as_sequence())
        .is_some_and(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str())
                .any(|pat| Regex::new(pat).is_ok_and(|re| re.is_match(text)))
        })
}

pub(super) fn allowed_param(config: &CopConfig, source: &SourceFile, last: Node<'_>) -> bool {
    let Some(name) = call_method_name(source, last) else {
        return false;
    };
    listed(config, "AllowedMethods", name) || pattern_hit(config, &send_without_block(source, last))
}

pub(super) fn ambiguous_brace_param(source: &SourceFile, last: Node<'_>) -> bool {
    is_call(last)
        && attached_block(last).is_some_and(|b| b.kind() == "block")
        && argument_nodes(last).is_empty()
        && !lambda_or_proc(source, last)
}

pub(super) fn allowed_outer(
    source: &SourceFile,
    node: Node<'_>,
    last: Node<'_>,
    config: &CopConfig,
) -> bool {
    call_method_name(source, node).is_some_and(operator_or_assign)
        || allowed_param(config, source, last)
}

pub(super) fn method_name<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a str {
    call_method_name(source, node)
        .and_then(|b| std::str::from_utf8(b).ok())
        .unwrap_or("call")
}
