//! Handleability guards for Style/HashEachMethods: converter receivers,
//! hash mutation, literal roots, and the AllowedReceivers option.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) const ARRAY_CONVERTER_METHODS: &[&[u8]] = &[
    b"assoc", b"chunk", b"flatten", b"rassoc", b"sort", b"sort_by", b"to_a",
];
const DEFAULT_ALLOWED_RECEIVERS: &[&str] = &["Thread.current"];

/// The block node is a field of its call; the call is the parent.
pub(super) fn block_call<'a>(block: Node<'a>) -> Option<Node<'a>> {
    block.parent().filter(|c| matches!(c.kind(), "call" | "command" | "command_call"))
}

pub(super) fn params_of(block: Node<'_>) -> Option<Node<'_>> {
    block.child_by_field_name("parameters")
}

pub(super) fn param_names<'a>(params: Node<'a>) -> Vec<Node<'a>> {
    let mut cur = params.walk();
    params.named_children(&mut cur).collect()
}

/// Innermost receiver of the call chain; None for receiver-less calls
/// (reference `root_receiver` returns nil and skips those).
pub(super) fn root_receiver<'a>(call: Node<'a>) -> Option<Node<'a>> {
    let mut node = call_receiver(call)?;
    loop {
        match call_receiver(node) {
            Some(recv) => node = recv,
            None => return Some(node),
        }
    }
}

pub(super) fn is_literal(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "array"
            | "hash"
            | "string"
            | "simple_symbol"
            | "symbol"
            | "integer"
            | "float"
            | "rational"
            | "complex"
            | "string_array"
            | "symbol_array"
            | "regex"
            | "true"
            | "false"
            | "nil"
            | "range"
    )
}

pub(super) fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

pub(super) fn bytes<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    &source.as_bytes()[node.start_byte()..node.end_byte()]
}

/// Reference `handleable?` guards (converter receiver, mutation, literal root).
pub(super) fn handleable(source: &SourceFile, block: Node<'_>) -> bool {
    let Some(call) = block_call(block) else {
        return false;
    };
    if use_array_converter(source, call) {
        return false;
    }
    let Some(root) = root_receiver(call) else {
        return false;
    };
    if hash_mutated(source, block, root) {
        return false;
    }
    !is_literal(root) || root.kind() == "hash"
}

/// `hash.sort.each { }` — a converter method directly precedes `each`.
fn use_array_converter(source: &SourceFile, call: Node<'_>) -> bool {
    call_receiver(call)
        .filter(|r| matches!(r.kind(), "call" | "command" | "command_call"))
        .is_some_and(|r| {
            ARRAY_CONVERTER_METHODS.contains(&call_method_name(source, r).unwrap_or(b""))
        })
}

fn hash_mutated(source: &SourceFile, block: Node<'_>, root: Node<'_>) -> bool {
    let root_src = bytes(source, root).to_vec();
    let mut found = false;
    // Reference anchors the mutation matcher at the whole file: any
    // `root[...] = ...` anywhere suppresses the offense.
    let mut anc = block;
    while let Some(p) = anc.parent() {
        anc = p;
    }
    walk_descendants(anc, &mut |n| {
        if found || !matches!(n.kind(), "call" | "command" | "command_call") {
            return;
        }
        if call_method_name(source, n) != Some(b"[]=") {
            return;
        }
        if let Some(recv) = call_receiver(n) {
            if bytes(source, recv) == root_src.as_slice() {
                found = true;
            }
        }
    });
    found
}

pub(super) fn walk_descendants(node: Node<'_>, f: &mut impl FnMut(Node<'_>)) {
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        f(child);
        walk_descendants(child, f);
    }
}

pub(super) fn allowed_receiver(source: &SourceFile, receiver: Node<'_>, config: &CopConfig) -> bool {
    let name = text(source, receiver);
    allowed_names(config).iter().any(|a| *a == name)
}

/// AllowedReceivers option, defaulting to `Thread.current`.
fn allowed_names(config: &CopConfig) -> Vec<String> {
    config
        .options
        .get("AllowedReceivers")
        .and_then(|v| v.as_sequence())
        .map(|seq| seq.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_else(|| {
            DEFAULT_ALLOWED_RECEIVERS
                .iter()
                .map(|s| (*s).to_string())
                .collect()
        })
}

pub(super) fn format_message(prefer: &str, current: &str) -> String {
    format!("Use `{prefer}` instead of `{current}`.")
}
