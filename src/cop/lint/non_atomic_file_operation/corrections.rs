//! Correction machinery for Lint/NonAtomicFileOperation: replacement
//! method selection and the multi-site rewrite of the guarded operation.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, end_keyword, for_each_descendant, is_const_named, node_bytes,
    node_text, push_replace,
};
use crate::correction::Correction;
use crate::parse::source::SourceFile;

pub(super) const MAKE_FORCE_METHODS: &[&str] = &["makedirs", "mkdir_p", "mkpath"];
pub(super) const MAKE_METHODS: &[&str] = &["mkdir"];
pub(super) const REMOVE_FORCE_METHODS: &[&str] = &["rm_f", "rm_rf"];
pub(super) const REMOVE_METHODS: &[&str] = &[
    "remove", "delete", "unlink", "remove_file", "rm", "rmdir", "safe_unlink",
];
pub(super) const RECURSIVE_REMOVE_METHODS: &[&str] = &["remove_dir", "remove_entry", "remove_entry_secure"];


pub(super) fn replacement_method(method: &[u8]) -> String {
    let name = String::from_utf8_lossy(method).into_owned();
    if MAKE_METHODS.contains(&name.as_str()) {
        "mkdir_p".into()
    } else if REMOVE_METHODS.contains(&name.as_str()) {
        "rm_f".into()
    } else if RECURSIVE_REMOVE_METHODS.contains(&name.as_str()) {
        "rm_rf".into()
    } else {
        name
    }
}

pub(super) fn const_display(source: &SourceFile, receiver: Node<'_>) -> String {
    if receiver.kind() == "scope_resolution" {
        receiver
            .child_by_field_name("name")
            .map(|n| node_text(source, n).to_string())
            .unwrap_or_default()
    } else {
        node_text(source, receiver).to_string()
    }
}

pub(super) fn const_name_node(receiver: Node<'_>) -> Node<'_> {
    if receiver.kind() == "scope_resolution" {
        receiver
            .child_by_field_name("name")
            .unwrap_or(receiver)
    } else {
        receiver
    }
}


pub(super) fn force_option(source: &SourceFile, root: Node<'_>, value: bool) -> bool {
    let mut found = false;
    for_each_descendant(root, |n| {
        if n.kind() != "pair" {
            return;
        }
        let mut cur = n.walk();
        let kids: Vec<Node<'_>> = n.named_children(&mut cur).collect();
        let value_kind = if value { "true" } else { "false" };
        if matches!(kids.as_slice(), [key, val]
            if node_bytes(source, *key) == b"force" && val.kind() == value_kind)
        {
            found = true;
        }
    });
    found
}

pub(super) fn keyword_start(source: &SourceFile, parent: Node<'_>) -> usize {
    if parent.kind().contains("modifier") {
        let mut cur = parent.walk();
        if let Some(kw) = parent
            .children(&mut cur)
            .find(|c| !c.is_named() && matches!(node_bytes(source, *c), b"if" | b"unless"))
        {
            return kw.start_byte();
        }
    }
    parent.start_byte()
}

pub(super) fn condition_end(parent: Node<'_>) -> usize {
    parent
        .child_by_field_name("condition")
        .map(|c| c.end_byte())
        .unwrap_or_else(|| parent.start_byte())
}


pub(super) fn apply_correction(
    cop_name: &'static str,
    source: &SourceFile,
    node: Node<'_>,
    parent: Node<'_>,
    start: usize,
    end: usize,
    corrections: &mut Option<&mut Vec<Correction>>,
) -> bool {
    if !push_replace(corrections, start, end, "", cop_name) {
        return false;
    }
    correct_receiver(corrections, node, cop_name);
    correct_selector(corrections, cop_name, source, node);
    correct_mode_keyword(corrections, cop_name, source, node);
    drop_condition(corrections, cop_name, node, parent, start);
    true
}

fn correct_receiver(
    corrections: &mut Option<&mut Vec<Correction>>,
    node: Node<'_>,
    cop_name: &'static str,
) {
    if let Some(receiver) = node.child_by_field_name("receiver") {
        push_replace(
            corrections,
            const_name_node(receiver).start_byte(),
            const_name_node(receiver).end_byte(),
            "FileUtils",
            cop_name,
        );
    }
}

fn correct_selector(
    corrections: &mut Option<&mut Vec<Correction>>,
    cop_name: &'static str,
    source: &SourceFile,
    node: Node<'_>,
) {
    let Some(selector) = node
        .child_by_field_name("method")
        .or_else(|| node.child_by_field_name("name"))
    else {
        return;
    };
    push_replace(
        corrections,
        selector.start_byte(),
        selector.end_byte(),
        replacement_method(call_method_name(source, node).unwrap_or(b"")),
        cop_name,
    );
}

fn correct_mode_keyword(
    corrections: &mut Option<&mut Vec<Correction>>,
    cop_name: &'static str,
    source: &SourceFile,
    node: Node<'_>,
) {
    if !require_mode_keyword(source, node) {
        return;
    }
    if let Some(last) = argument_nodes(node).last() {
        push_replace(corrections, last.start_byte(), last.start_byte(), "mode: ", cop_name);
    }
}

fn drop_condition(
    corrections: &mut Option<&mut Vec<Correction>>,
    cop_name: &'static str,
    node: Node<'_>,
    parent: Node<'_>,
    start: usize,
) {
    if parent.kind().contains("modifier") {
        push_replace(corrections, node.end_byte(), start, "", cop_name);
    } else if let Some(end_kw) = end_keyword(parent) {
        push_replace(corrections, end_kw.start_byte(), end_kw.end_byte(), "", cop_name);
    }
}

pub(super) fn force_method(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(method) = call_method_name(source, node) else {
        return false;
    };
    let name = String::from_utf8_lossy(method).into_owned();
    (MAKE_FORCE_METHODS.contains(&name.as_str()) || REMOVE_FORCE_METHODS.contains(&name.as_str()))
        || force_option(source, node, true)
}

pub(super) fn require_mode_keyword(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(receiver) = node.child_by_field_name("receiver") else {
        return false;
    };
    if !is_const_named(source, receiver, b"Dir") {
        return false;
    }
    replacement_method(call_method_name(source, node).unwrap_or(b"")) == "mkdir_p"
        && argument_nodes(node).len() == 2
}

