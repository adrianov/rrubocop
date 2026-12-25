//! Corrections for Lint/NonDeterministicRequireOrder: insert `.sort`
//! before `each` or move the `&method(:require)` pass after `.sort.each`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_receiver, push_replace};
use crate::correction::Correction;
use crate::parse::source::SourceFile;

pub(super) fn node_source(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}


pub(super) fn correct_block(
    cop_name: &'static str,
    source: &SourceFile,
    send_node: Node<'_>,
    block_node: Node<'_>,
    glob_direct: bool,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let Some(prefix) = loop_prefix(source, send_node, block_node, glob_direct) else {
        return;
    };
    push_replace(
        &mut corrections,
        send_node.start_byte(),
        block_node.start_byte(),
        format!("{prefix}.sort.each"),
        cop_name,
    );
}

/// Receiver text the `.sort.each` insert attaches to.
fn loop_prefix(
    source: &SourceFile,
    send_node: Node<'_>,
    block_node: Node<'_>,
    glob_direct: bool,
) -> Option<String> {
    if glob_direct {
        // ts call spans include the attached block — trim it off.
        let mut text = node_source(source, send_node);
        let block_text = node_source(source, block_node);
        if send_node.end_byte() > block_node.start_byte() {
            text.truncate(text.len() - block_text.len());
        }
        return Some(text.trim_end().to_string());
    }
    call_receiver(send_node).map(|r| node_source(source, r))
}

pub(super) fn correct_block_pass(
    cop_name: &'static str,
    source: &SourceFile,
    parent: Node<'_>,
    pass: Node<'_>,
    glob_direct: bool,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    if glob_direct {
        pass_to_call_tail(cop_name, source, parent, pass, &mut corrections);
    } else {
        rename_selector(cop_name, parent, &mut corrections);
    }
}

/// `Dir.glob(x, &method(:require))` → drop the pass, append `.sort.each(&method(:require))`.
fn pass_to_call_tail(
    cop_name: &'static str,
    source: &SourceFile,
    parent: Node<'_>,
    pass: Node<'_>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let args = argument_nodes(parent);
    let Some(pos) = args.iter().position(|a| a.id() == pass.id()) else {
        return;
    };
    let prev_end = if pos > 0 {
        args[pos - 1].end_byte()
    } else {
        pass.start_byte()
    };
    push_replace(corrections, prev_end, pass.end_byte(), "", cop_name);
    push_replace(
        corrections,
        parent.end_byte(),
        parent.end_byte(),
        format!(".sort.each({})", node_source(source, pass)),
        cop_name,
    );
}

/// `Dir[x].each(&method(:require))` → `Dir[x].sort.each(&method(:require))`.
fn rename_selector(
    cop_name: &'static str,
    parent: Node<'_>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(selector) = parent
        .child_by_field_name("method")
        .or_else(|| parent.child_by_field_name("name"))
    else {
        return;
    };
    push_replace(
        corrections,
        selector.start_byte(),
        selector.end_byte(),
        "sort.each",
        cop_name,
    );
}

