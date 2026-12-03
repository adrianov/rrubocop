//! Detect Rails.env == / != comparisons.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_bytes, node_text,
};
use crate::parse::source::SourceFile;

use super::super::util::Hit;

const SYM_MSG: &str =
    "Do not compare `Rails.env` with a symbol, it will always evaluate to `false`.";

fn is_rails_env(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command")
        && call_method_name(source, node) == Some(b"env")
        && call_receiver(node).is_some_and(|r| is_const_named(source, r, b"Rails"))
}

fn is_rails_env_to_sym(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command")
        && call_method_name(source, node) == Some(b"to_sym")
        && call_receiver(node).is_some_and(|r| is_rails_env(source, r))
}

fn rails_side(source: &SourceFile, node: Node<'_>) -> bool {
    is_rails_env(source, node) || is_rails_env_to_sym(source, node)
}

fn str_content<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a str> {
    if node.kind() != "string" {
        return None;
    }
    let mut cur = node.walk();
    let content = node
        .named_children(&mut cur)
        .find(|n| n.kind() == "string_content")?;
    std::str::from_utf8(node_bytes(source, content)).ok()
}

fn sym_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "simple_symbol" => Some(node_text(source, node).trim_start_matches(':').to_string()),
        "symbol" => {
            let mut cur = node.walk();
            node.named_children(&mut cur)
                .find(|n| n.kind() == "string_content")
                .and_then(|c| std::str::from_utf8(node_bytes(source, c)).ok())
                .map(str::to_string)
        }
        _ => None,
    }
}

fn other_ok(source: &SourceFile, other: Node<'_>) -> bool {
    str_content(source, other).is_some() || sym_name(source, other).is_some()
}

fn env_name(source: &SourceFile, other: Node<'_>) -> Option<String> {
    str_content(source, other)
        .map(str::to_string)
        .or_else(|| sym_name(source, other))
}

fn rails_env_source(source: &SourceFile, rails: Node<'_>) -> String {
    if is_rails_env_to_sym(source, rails) {
        call_receiver(rails)
            .map(|r| node_text(source, r))
            .unwrap_or_else(|| "Rails.env".into())
    } else {
        node_text(source, rails)
    }
}

fn sides_from<'a>(
    source: &SourceFile,
    left: Node<'a>,
    right: Node<'a>,
    is_neq: bool,
) -> Option<(Node<'a>, Node<'a>, bool, bool)> {
    if rails_side(source, left) && other_ok(source, right) {
        return Some((left, right, is_neq, sym_name(source, right).is_some()));
    }
    if rails_side(source, right) && other_ok(source, left) {
        return Some((right, left, is_neq, sym_name(source, left).is_some()));
    }
    None
}

fn binary_cmp<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, bool, bool)> {
    let mut cur = node.walk();
    let kids: Vec<_> = node.children(&mut cur).collect();
    let left = *kids.first()?;
    let op = kids.get(1)?;
    let right = *kids.get(2)?;
    let is_neq = match node_bytes(source, *op) {
        b"==" => false,
        b"!=" => true,
        _ => return None,
    };
    sides_from(source, left, right, is_neq)
}

fn call_cmp<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, bool, bool)> {
    let method = call_method_name(source, node)?;
    let is_neq = match method {
        b"==" => false,
        b"!=" => true,
        _ => return None,
    };
    sides_from(
        source,
        call_receiver(node)?,
        argument_nodes(node).into_iter().next()?,
        is_neq,
    )
}

fn cmp_from<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, bool, bool)> {
    if node.kind() == "binary" {
        binary_cmp(source, node)
    } else {
        call_cmp(source, node)
    }
}

pub(super) fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let (rails_side, other, is_neq, other_sym) = cmp_from(source, node)?;
    let name = env_name(source, other)?;
    let prefer = format!(
        "{}{}.{}?",
        if is_neq { "!" } else { "" },
        rails_env_source(source, rails_side),
        name
    );
    let msg = if other_sym {
        SYM_MSG.to_string()
    } else {
        format!("Favor `{prefer}` over `{}`.", node_text(source, node))
    };
    Some(Hit::node(node, msg).edit(node.start_byte(), node.end_byte(), prefer))
}
