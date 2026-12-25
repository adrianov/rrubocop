//! `ENV[...]` shape detection and replacement text for FetchEnvVar.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

const MSG_WITH_NIL: &str = "Use `ENV.fetch(%key, nil)` instead of `ENV[%key]`.";
const MSG_WITHOUT_NIL: &str = "Use `ENV.fetch(%key)` instead of `ENV[%key]`.";

fn element_recv<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("receiver")
        .or_else(|| node.child_by_field_name("object"))
}

/// Index expression of an `element_reference` (second named child).
fn element_index<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let recv = element_recv(node)?;
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.id() != recv.id())
        .next()
}

pub fn env_bracket<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() != "element_reference" {
        return None;
    }
    // `(const nil? :ENV)` — plain constant only (::ENV is not matched, parity).
    let recv = element_recv(node)?;
    if recv.kind() != "constant" || node_bytes(source, recv) != b"ENV" {
        return None;
    }
    element_index(node)
}

pub fn allowed_var(source: &SourceFile, config: &CopConfig, name: Node<'_>) -> bool {
    let Some(content) = string_content(source, name) else {
        return false;
    };
    config
        .options
        .get("AllowedVars")
        .and_then(|v| v.as_sequence())
        .is_some_and(|list| {
            list.iter().filter_map(|x| x.as_str()).any(|s| s == content)
        })
}

fn string_content(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if node.kind() != "string" {
        return None;
    }
    let mut out = Vec::new();
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if child.kind() == "string_content" {
            out.extend_from_slice(node_bytes(source, child));
        }
    }
    Some(String::from_utf8_lossy(&out).into_owned())
}

/// Offense message for a flagged `ENV[...]`.
pub fn fetch_msg(default_to_nil: bool, key: &str) -> String {
    let template = if default_to_nil {
        MSG_WITH_NIL
    } else {
        MSG_WITHOUT_NIL
    };
    template.replace("%key", key)
}

/// Replacement code for the flagged `ENV[...]`.
pub fn new_code(source: &SourceFile, name: Node<'_>, default_to_nil: bool) -> String {
    let key = String::from_utf8_lossy(node_bytes(source, name));
    if default_to_nil {
        format!("ENV.fetch({key}, nil)")
    } else {
        format!("ENV.fetch({key})")
    }
}
