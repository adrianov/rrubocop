use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_text,
};
use crate::parse::source::SourceFile;

pub(super) struct Hit {
    pub offense_start: usize,
    pub replace_start: usize,
    pub replace_end: usize,
    pub replacement: String,
}

pub(super) fn detect(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    match node.kind() {
        "call" | "command" | "command_call" => {
            hit_array_call(source, node).or_else(|| hit_array_new(source, node))
        }
        "element_reference" => hit_element_ref(source, node),
        _ => None,
    }
}

fn array_const(source: &SourceFile, node: Node<'_>) -> bool {
    is_const_named(source, node, b"Array")
}

fn single_array_arg(node: Node<'_>) -> Option<Node<'_>> {
    let args = argument_nodes(node);
    let arg = *args.first()?;
    (args.len() == 1 && arg.kind() == "array").then_some(arg)
}

fn hit_array_call(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if call_receiver(node).is_some() {
        return None;
    }
    let meth = node.child_by_field_name("method")?;
    if !array_const(source, meth) {
        return None;
    }
    let arg = single_array_arg(node)?;
    Some(Hit {
        offense_start: meth.start_byte(),
        replace_start: node.start_byte(),
        replace_end: node.end_byte(),
        replacement: node_text(source, arg),
    })
}

fn hit_array_new(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if call_method_name(source, node) != Some(b"new") {
        return None;
    }
    let recv = call_receiver(node)?;
    if !array_const(source, recv) {
        return None;
    }
    let arg = single_array_arg(node)?;
    Some(Hit {
        offense_start: recv.start_byte(),
        replace_start: node.start_byte(),
        replace_end: node.end_byte(),
        replacement: node_text(source, arg),
    })
}

fn hit_element_ref(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let obj = node.child_by_field_name("object")?;
    if !array_const(source, obj) {
        return None;
    }
    Some(Hit {
        offense_start: obj.start_byte(),
        replace_start: node.start_byte(),
        replace_end: node.end_byte(),
        replacement: array_literal(source, node, obj),
    })
}

fn array_literal(source: &SourceFile, node: Node<'_>, obj: Node<'_>) -> String {
    let mut cur = node.walk();
    let elems: Vec<_> = node
        .named_children(&mut cur)
        .filter(|c| c.id() != obj.id())
        .collect();
    if elems.is_empty() {
        return "[]".to_string();
    }
    let inner = elems
        .iter()
        .map(|e| node_text(source, *e))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{inner}]")
}
