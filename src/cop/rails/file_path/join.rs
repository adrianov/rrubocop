//! Rails.root.join style checks.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_text};
use crate::parse::source::SourceFile;

use super::super::util::Hit;
use super::util::{is_rails_root, str_content};

fn slash_args_ok(source: &SourceFile, args: &[Node<'_>]) -> bool {
    args.len() > 1
        && args.iter().all(|a| {
            a.kind() == "string" && str_content(source, *a).is_some_and(|s| !s.contains('/'))
        })
}

fn joined_path(source: &SourceFile, args: &[Node<'_>]) -> String {
    args.iter()
        .filter_map(|a| str_content(source, *a))
        .collect::<Vec<_>>()
        .join("/")
}

fn slash_hit(source: &SourceFile, node: Node<'_>, args: &[Node<'_>]) -> Option<Hit> {
    if !slash_args_ok(source, args) {
        return None;
    }
    let joined = joined_path(source, args);
    let first = args.first()?;
    let last = args.last()?;
    Some(
        Hit::node(node, format!("Prefer `Rails.root.join('{joined}')`.")).edit(
            first.start_byte(),
            last.end_byte(),
            format!("'{joined}'"),
        ),
    )
}

fn args_style_hit(source: &SourceFile, node: Node<'_>, args: &[Node<'_>]) -> Option<Hit> {
    if args.len() != 1 {
        return None;
    }
    let content = str_content(source, args[0])?;
    if !content.contains('/') {
        return None;
    }
    let parts: Vec<_> = content.split('/').map(|p| format!("'{p}'")).collect();
    Some(
        Hit::node(
            node,
            format!("Prefer `Rails.root.join({})`.", parts.join(", ")),
        )
        .edit(args[0].start_byte(), args[0].end_byte(), parts.join(", ")),
    )
}

fn is_join_call(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command")
        && call_method_name(source, node) == Some(b"join")
}

pub(super) fn root_join_hit(
    source: &SourceFile,
    node: Node<'_>,
    slashes: bool,
) -> Option<Hit> {
    if !is_join_call(source, node) {
        return None;
    }
    if !call_receiver(node).is_some_and(|r| is_rails_root(source, r)) {
        return None;
    }
    let args = argument_nodes(node);
    if slashes {
        slash_hit(source, node, &args)
    } else {
        args_style_hit(source, node, &args)
    }
}

fn file_const_recv(source: &SourceFile, node: Node<'_>) -> bool {
    call_receiver(node).is_some_and(|r| crate::cop::shared::is_const_named(source, r, b"File"))
}

fn rest_args(source: &SourceFile, args: &[Node<'_>]) -> String {
    args.iter()
        .skip(1)
        .map(|a| node_text(source, *a))
        .collect::<Vec<_>>()
        .join(", ")
}

fn rails_root_first(source: &SourceFile, args: &[Node<'_>]) -> bool {
    args.first().is_some_and(|a| is_rails_root(source, *a))
}

pub(super) fn file_join_hit(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if !is_join_call(source, node) || !file_const_recv(source, node) {
        return None;
    }
    let args = argument_nodes(node);
    if !rails_root_first(source, &args) {
        return None;
    }
    Some(
        Hit::node(node, "Prefer `Rails.root.join(...)`.".to_string()).edit(
            node.start_byte(),
            node.end_byte(),
            format!("Rails.root.join({})", rest_args(source, &args)),
        ),
    )
}
