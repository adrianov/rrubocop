//! Public detection entry points for CreateList.

use tree_sitter::Node;

use super::helpers::{int_lit, push_range, repeat_count, MSG_CREATE_LIST};
use super::nodes::{block_uses_arg, create_has_call_arg, only_factory, same_creates};
use super::CreateList;
use crate::cop::factory_bot::support::call_args;
use crate::cop::shared::{call_method_name, call_receiver, method_node, node_bytes};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub(super) fn check_block(
    cop: &CreateList,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(block) = node.child_by_field_name("block") else {
        return;
    };
    let Some(count) = repeat_count(source, node) else {
        return;
    };
    if count < 2 || block_uses_arg(source, block) {
        return;
    }
    let Some(body) = block.child_by_field_name("body") else {
        return;
    };
    let Some(create) = only_factory(source, body) else {
        return;
    };
    if create_has_call_arg(create) {
        return;
    }
    let meth = method_node(node).unwrap_or(node);
    push_range(
        cop,
        source,
        meth.start_byte(),
        meth.end_byte(),
        MSG_CREATE_LIST.to_string(),
        diagnostics,
    );
}

pub(super) fn check_array(
    cop: &CreateList,
    source: &SourceFile,
    node: Node<'_>,
    style: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(count) = same_creates(source, node) else {
        return;
    };
    let msg = if style == "create_list" {
        MSG_CREATE_LIST.to_string()
    } else {
        format!("Prefer {count}.times.map.")
    };
    push_range(
        cop,
        source,
        node.start_byte(),
        node.end_byte(),
        msg,
        diagnostics,
    );
}

fn create_list_ok(source: &SourceFile, node: Node<'_>) -> bool {
    if call_method_name(source, node) != Some(b"create_list") {
        return false;
    }
    match call_receiver(node) {
        None => true,
        Some(recv) => {
            let name = recv.child_by_field_name("name").unwrap_or(recv);
            matches!(recv.kind(), "constant" | "scope_resolution")
                && matches!(node_bytes(source, name), b"FactoryBot" | b"FactoryGirl")
        }
    }
}

fn n_times_count(source: &SourceFile, node: Node<'_>) -> Option<i64> {
    let args = call_args(node);
    if !args.first().is_some_and(|a| a.is_sym()) {
        return None;
    }
    let count = int_lit(source, args.get(1)?.nodes[0])?;
    (count >= 2).then_some(count)
}

pub(super) fn check_n_times(
    cop: &CreateList,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if !create_list_ok(source, node) {
        return;
    }
    let Some(count) = n_times_count(source, node) else {
        return;
    };
    let meth = method_node(node).unwrap_or(node);
    push_range(
        cop,
        source,
        meth.start_byte(),
        meth.end_byte(),
        format!("Prefer {count}.times.map."),
        diagnostics,
    );
}
