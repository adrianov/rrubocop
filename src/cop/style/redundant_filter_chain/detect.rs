use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) struct Hit {
    pub sel_start: usize,
    pub sel_end: usize,
    pub remove_start: usize,
    pub remove_end: usize,
    pub prefer: &'static str,
    pub msg: String,
}

pub(super) fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    let pred = call_method_name(source, node)?;
    let prefer = replacement_for(pred)?;
    if blocked(pred, node, config) {
        return None;
    }
    let select = select_call(node)?;
    let first = call_method_name(source, select)?;
    if !is_selectish(first) || !has_args_or_block(select) {
        return None;
    }
    build_hit(select, node, first, pred, prefer)
}

fn blocked(pred: &[u8], node: Node<'_>, config: &CopConfig) -> bool {
    (rails_pred(pred) && !config.get_bool("ActiveSupportExtensionsEnabled", false))
        || has_args_or_block(node)
}

fn build_hit(
    select: Node<'_>,
    node: Node<'_>,
    first: &[u8],
    pred: &[u8],
    prefer: &'static str,
) -> Option<Hit> {
    let sel_method = select.child_by_field_name("method")?;
    let pred_method = node.child_by_field_name("method")?;
    let first_s = std::str::from_utf8(first).unwrap_or("select");
    let pred_s = std::str::from_utf8(pred).unwrap_or("any?");
    Some(Hit {
        sel_start: sel_method.start_byte(),
        sel_end: sel_method.end_byte(),
        remove_start: select.end_byte(),
        remove_end: pred_method.end_byte(),
        prefer,
        msg: format!("Use `{prefer}` instead of `{first_s}.{pred_s}`."),
    })
}

fn is_selectish(name: &[u8]) -> bool {
    matches!(name, b"select" | b"filter" | b"find_all")
}

fn replacement_for(pred: &[u8]) -> Option<&'static str> {
    match pred {
        b"any?" => Some("any?"),
        b"empty?" | b"none?" => Some("none?"),
        b"one?" => Some("one?"),
        b"many?" => Some("many?"),
        b"present?" => Some("any?"),
        _ => None,
    }
}

fn rails_pred(name: &[u8]) -> bool {
    matches!(name, b"many?" | b"present?")
}

fn select_call(node: Node<'_>) -> Option<Node<'_>> {
    let recv = call_receiver(node)?;
    matches!(recv.kind(), "call" | "command" | "command_call").then_some(recv)
}

fn has_args_or_block(node: Node<'_>) -> bool {
    node.child_by_field_name("arguments").is_some()
        || node.child_by_field_name("block").is_some()
        || {
            let mut cur = node.walk();
            node.named_children(&mut cur)
                .any(|c| matches!(c.kind(), "block" | "do_block" | "block_argument"))
        }
}
