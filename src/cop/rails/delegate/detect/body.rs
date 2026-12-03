//! Detect trivial one-line method wrappers suitable for `delegate`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, node_bytes, node_text,
};
use crate::parse::source::SourceFile;

fn method_name<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    if node.kind() != "method" {
        return None;
    }
    node.child_by_field_name("name")
        .or_else(|| {
            let mut cur = node.walk();
            node.named_children(&mut cur)
                .find(|n| n.kind() == "identifier")
        })
        .map(|n| node_bytes(source, n))
}

fn method_body<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("body")
        .or_else(|| {
            let mut cur = node.walk();
            node.named_children(&mut cur).find(|n| {
                matches!(
                    n.kind(),
                    "body_statement" | "call" | "command" | "assignment"
                )
            })
        })
        .and_then(|body| {
            if body.kind() == "body_statement" {
                let mut cur = body.walk();
                body.named_children(&mut cur).next()
            } else {
                Some(body)
            }
        })
}

fn has_params(node: Node<'_>) -> bool {
    node.child_by_field_name("parameters")
        .is_some_and(|p| p.named_child_count() > 0)
}

fn has_safe_nav(source: &SourceFile, body: Node<'_>) -> bool {
    let mut cur = body.walk();
    body.children(&mut cur)
        .any(|c| node_bytes(source, c) == b"&.")
}

fn to_target(source: &SourceFile, recv: Node<'_>) -> Option<String> {
    match recv.kind() {
        "identifier" | "instance_variable" | "class_variable" | "global_variable" => {
            Some(node_text(source, recv))
        }
        "self" => Some("self".into()),
        "constant" | "scope_resolution" => Some(node_text(source, recv)),
        "call" | "command"
            if call_method_name(source, recv) == Some(b"class")
                && call_receiver(recv).is_some_and(|r| r.kind() == "self") =>
        {
            Some("self.class".into())
        }
        _ => None,
    }
}

fn prefixed_match(name_s: &str, to: &str, called_s: &str) -> bool {
    let prefix = to.trim_start_matches('@').trim_start_matches(':');
    name_s == format!("{prefix}_{called_s}")
}

fn call_body<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, &'a [u8], String)> {
    let body = method_body(node)?;
    if !matches!(body.kind(), "call" | "command") || has_safe_nav(source, body) {
        return None;
    }
    let recv = call_receiver(body)?;
    let called = call_method_name(source, body)?;
    if !argument_nodes(body).is_empty() {
        return None;
    }
    Some((body, called, to_target(source, recv)?))
}

fn match_names(name: &[u8], called: &[u8], to: String) -> Option<(String, String, bool)> {
    let name_s = std::str::from_utf8(name).ok()?;
    let called_s = std::str::from_utf8(called).ok()?;
    if called_s == name_s {
        return Some((called_s.into(), to, false));
    }
    prefixed_match(name_s, &to, called_s).then(|| (called_s.into(), to, true))
}

pub(super) fn trivial_delegate(
    source: &SourceFile,
    node: Node<'_>,
) -> Option<(String, String, bool)> {
    let name = method_name(source, node)?;
    if has_params(node) {
        return None;
    }
    let (_body, called, to) = call_body(source, node)?;
    match_names(name, called, to)
}

fn privacy_name<'a>(source: &'a SourceFile, child: Node<'_>) -> Option<&'a [u8]> {
    call_method_name(source, child).or_else(|| {
        (child.kind() == "identifier").then(|| node_bytes(source, child))
    })
}

pub(super) fn private_or_protected(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    let mut seen_priv = false;
    let mut cur = parent.walk();
    for child in parent.named_children(&mut cur) {
        if child.id() == node.id() {
            return seen_priv;
        }
        if !matches!(child.kind(), "call" | "command" | "identifier") {
            continue;
        }
        match privacy_name(source, child) {
            Some(b"private" | b"protected") => seen_priv = true,
            Some(b"public") => seen_priv = false,
            _ => {}
        }
    }
    false
}
