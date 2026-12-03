//! Predicate / equality / case checks for Rails.env.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, method_node, node_bytes,
    node_text,
};
use crate::parse::source::SourceFile;

use super::super::util::Hit;
use super::suggest::message;

fn is_rails_env(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command")
        && call_method_name(source, node) == Some(b"env")
        && call_receiver(node).is_some_and(|r| is_const_named(source, r, b"Rails"))
}

fn str_value(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if node.kind() != "string" {
        return None;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .find(|n| n.kind() == "string_content")
        .map(|c| node_text(source, c))
}

fn allowed_envs(envs: &[String], with_local: bool) -> Vec<String> {
    let mut allowed = envs.to_vec();
    if with_local {
        allowed.push("local".into());
    }
    allowed
}

fn predicate_name<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a str> {
    let method = call_method_name(source, node)?;
    if !method.ends_with(b"?") {
        return None;
    }
    if !call_receiver(node).is_some_and(|r| is_rails_env(source, r)) {
        return None;
    }
    Some(std::str::from_utf8(method).unwrap_or("?").trim_end_matches('?'))
}

pub(super) fn predicate_hit(
    source: &SourceFile,
    node: Node<'_>,
    envs: &[String],
    with_local: bool,
) -> Option<Hit> {
    let bare = predicate_name(source, node)?;
    let allowed = allowed_envs(envs, with_local);
    if allowed.iter().any(|e| e == bare) {
        return None;
    }
    Some(Hit::node(
        method_node(node).unwrap_or(node),
        message(bare, &allowed),
    ))
}

fn binary_sides<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    let mut cur = node.walk();
    let kids: Vec<_> = node.children(&mut cur).collect();
    let op = node_bytes(source, *kids.get(1)?);
    if !matches!(op, b"==" | b"===" | b"!=") {
        return None;
    }
    Some((*kids.first()?, *kids.get(2)?))
}

fn call_eq_sides<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    let method = call_method_name(source, node)?;
    if !matches!(method, b"==" | b"===" | b"!=") {
        return None;
    }
    Some((call_receiver(node)?, argument_nodes(node).into_iter().next()?))
}

fn equal_sides<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    if node.kind() == "binary" {
        binary_sides(source, node)
    } else {
        call_eq_sides(source, node)
    }
}

pub(super) fn equal_hit(source: &SourceFile, node: Node<'_>, envs: &[String]) -> Option<Hit> {
    let (left, right) = equal_sides(source, node)?;
    let str_node = if is_rails_env(source, left) {
        right
    } else if is_rails_env(source, right) {
        left
    } else {
        return None;
    };
    let name = str_value(source, str_node)?;
    if envs.iter().any(|e| e == &name) {
        return None;
    }
    Some(Hit::node(str_node, message(&name, envs)))
}

fn case_cond<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("value").or_else(|| {
        let mut cur = node.walk();
        node.named_children(&mut cur).next()
    })
}

fn when_unknowns(source: &SourceFile, branch: Node<'_>, envs: &[String]) -> Vec<Hit> {
    let mut out = Vec::new();
    let mut w = branch.walk();
    for cond_node in branch.named_children(&mut w) {
        if cond_node.kind() == "then" {
            break;
        }
        let Some(name) = str_value(source, cond_node) else {
            continue;
        };
        if envs.iter().any(|e| e == &name) {
            continue;
        }
        out.push(Hit::node(cond_node, message(&name, envs)));
    }
    out
}

pub(super) fn case_hits(source: &SourceFile, node: Node<'_>, envs: &[String]) -> Vec<Hit> {
    if node.kind() != "case" {
        return Vec::new();
    }
    let Some(cond) = case_cond(node) else {
        return Vec::new();
    };
    if !is_rails_env(source, cond) {
        return Vec::new();
    }
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|b| b.kind() == "when")
        .flat_map(|branch| when_unknowns(source, branch, envs))
        .collect()
}
