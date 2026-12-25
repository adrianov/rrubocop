//! `x.class`-chain analysis and allowlists for Style/ClassEqualityComparison.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes, node_text};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

const CLASS_NAME_METHODS: &[&[u8]] = &[b"name", b"to_s", b"inspect"];
const DEFAULT_ALLOWED_METHODS: &[&str] = &["==", "equal?", "eql?"];

/// `x.class` (returns Some((call, recv))) or `x.class.name`-style chains.
pub(crate) fn receiver_chain<'a>(
    source: &'a SourceFile,
    receiver: Node<'a>,
) -> Option<(Node<'a>, Option<Node<'a>>)> {
    if !is_call_like(receiver) {
        return None;
    }
    let name = call_method_name(source, receiver)?;
    if name == b"class" {
        return Some((receiver, call_receiver(receiver)));
    }
    if CLASS_NAME_METHODS.contains(&name) {
        return name_chain_parts(source, receiver);
    }
    None
}

fn name_chain_parts<'a>(
    source: &'a SourceFile,
    receiver: Node<'a>,
) -> Option<(Node<'a>, Option<Node<'a>>)> {
    let recv = call_receiver(receiver)?;
    let is_class_call = is_call_like(recv) && call_method_name(source, recv) == Some(b"class");
    is_class_call.then_some((recv, call_receiver(recv).filter(|_| true)))
}

fn is_call_like(node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command")
}

pub(crate) fn in_allowed_method(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    enclosing_method_name(source, node)
        .is_some_and(|name| method_allowed(config, name))
}

/// Name bytes of the `def` enclosing `node`, if any.
fn enclosing_method_name<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let mut cur = node;
    while let Some(parent) = cur.parent() {
        if matches!(parent.kind(), "method" | "singleton_method") {
            return parent.child_by_field_name("name").map(|n| node_bytes(source, n));
        }
        cur = parent;
    }
    None
}

fn method_allowed(config: &CopConfig, name: &[u8]) -> bool {
    let name_str = String::from_utf8_lossy(name).into_owned();
    if let Some(list) = configured(config, "AllowedMethods") {
        return list.contains(&name_str);
    }
    if let Some(patterns) = configured(config, "AllowedPatterns") {
        // RuboCop treats patterns as regexps; substring keeps the common
        // cases (plain names) working.
        return patterns.iter().any(|p| name_str.contains(p));
    }
    DEFAULT_ALLOWED_METHODS.contains(&name_str.as_str())
}

fn configured(config: &CopConfig, key: &str) -> Option<Vec<String>> {
    config
        .options
        .get(key)
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
}

pub(crate) fn is_interpolated_string(arg: Node<'_>) -> bool {
    arg.kind() == "string" && {
        let mut cur = arg.walk();
        arg.children(&mut cur).any(|c| c.kind() == "interpolation")
    }
}

/// Suggested class for `instance_of?(...)`; `None` when the type is unknown.
pub(crate) fn argument(
    source: &SourceFile,
    arg: Node<'_>,
    recv_method: &[u8],
    node: Node<'_>,
) -> Option<String> {
    if recv_method == b"class" {
        return Some(node_text(source, arg));
    }
    // Receiver was `x.class.name` / `.to_s` / `.inspect` — the argument is a
    // string name or something we cannot determine.
    named_receiver_argument(source, arg)
        .or_else(|| string_name_argument(source, arg, node))
        .or_else(|| unknown_identifier_argument(arg))
        .or_else(|| Some(node_text(source, arg)))
}

/// `var.class.name == other.name` — suggest the name-receiver text.
fn named_receiver_argument(source: &SourceFile, arg: Node<'_>) -> Option<String> {
    let is_name_call = matches!(arg.kind(), "call" | "command")
        && matches!(
            call_method_name(source, arg),
            Some(m) if CLASS_NAME_METHODS.contains(&m)
        );
    if !is_name_call {
        return None;
    }
    call_receiver(arg).map(|recv| node_text(source, recv))
}

/// `'Foo'` (prefixed with `::` when compared inside a class/module).
fn string_name_argument(source: &SourceFile, arg: Node<'_>, node: Node<'_>) -> Option<String> {
    if arg.kind() != "string" || is_interpolated_string(arg) {
        return None;
    }
    let mut value = node_text(source, arg)
        .trim_matches(|c| c == '"' || c == '\'')
        .to_string();
    if in_class_or_module(node) {
        value.insert_str(0, "::");
    }
    Some(value)
}

fn unknown_identifier_argument(arg: Node<'_>) -> Option<String> {
    if matches!(arg.kind(), "identifier" | "call" | "command" | "command_call") {
        Some(String::new())
    } else {
        None
    }
}

fn in_class_or_module(node: Node<'_>) -> bool {
    let mut cur = node;
    while let Some(parent) = cur.parent() {
        if matches!(parent.kind(), "class" | "module" | "sclass") {
            return true;
        }
        cur = parent;
    }
    false
}

/// The `.class` selector starts at the dot just before the method name.
pub(crate) fn selector_start(class_send: Node<'_>) -> usize {
    let method = class_send.child_by_field_name("method").unwrap_or(class_send);
    method.start_byte().saturating_sub(1)
}

pub(crate) fn anon_operator(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c).to_vec())
}
