//! Build DynamicFindBy offense hits.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_text,
};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

use super::super::util::Hit;
use super::parse::{
    allowed_methods, allowed_receivers, receiver_allowed, static_method_name,
};

fn method_str(source: &SourceFile, node: Node<'_>) -> Option<String> {
    std::str::from_utf8(call_method_name(source, node)?)
        .ok()
        .map(str::to_string)
}

fn skipped(source: &SourceFile, node: Node<'_>, config: &CopConfig, method: &str) -> bool {
    if allowed_methods(config).iter().any(|m| m == method) {
        return true;
    }
    if let Some(recv) = call_receiver(node).map(|r| node_text(source, r)) {
        if receiver_allowed(&recv, &allowed_receivers(config)) {
            return true;
        }
    }
    call_receiver(node).is_none()
}

fn kw_args(source: &SourceFile, columns: &[String], args: &[Node<'_>]) -> String {
    columns
        .iter()
        .zip(args.iter())
        .map(|(c, a)| format!("{c}: {}", node_text(source, *a)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn arg_range(node: Node<'_>, args: &[Node<'_>]) -> Option<(usize, usize)> {
    let args_node = node.child_by_field_name("arguments")?;
    Some((
        args.first()
            .map(|a| a.start_byte())
            .unwrap_or(args_node.start_byte()),
        args.last()
            .map(|a| a.end_byte())
            .unwrap_or(args_node.end_byte()),
    ))
}

fn args_match(columns: &[String], args: &[Node<'_>]) -> bool {
    !args
        .iter()
        .any(|a| matches!(a.kind(), "hash" | "splat_argument" | "pair"))
        && args.len() == columns.len()
}

fn build_hit(
    source: &SourceFile,
    node: Node<'_>,
    method: &str,
    static_name: &str,
    columns: &[String],
    args: &[Node<'_>],
) -> Hit {
    let meth = method_node(node).unwrap_or(node);
    let mut hit = Hit::node(
        node,
        format!("Use `{static_name}` instead of dynamic `{method}`."),
    )
    .edit(meth.start_byte(), meth.end_byte(), static_name);
    if let Some((start, end)) = arg_range(node, args) {
        hit = hit.edit(start, end, kw_args(source, columns, args));
    }
    hit
}

pub(super) fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    let method = method_str(source, node)?;
    if skipped(source, node, config, &method) {
        return None;
    }
    let (static_name, columns) = static_method_name(&method)?;
    let args = argument_nodes(node);
    if !args_match(&columns, &args) {
        return None;
    }
    Some(build_hit(
        source,
        node,
        &method,
        &static_name,
        &columns,
        &args,
    ))
}
