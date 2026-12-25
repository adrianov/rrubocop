//! Pipeline-shape detection for Style/ransformValues.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver,
};
use crate::parse::source::SourceFile;

use super::matchers::{
    array_receiver, block_body, block_call, bytes_of, captures_from_pair, element_ref_args,
    is_hash_const, keyed_assignment, lvar_named, plain_params, Captures,
};

/// `each_with_object({}) { |(k, v), memo| memo[k] = expr(v) }`.
pub(super) fn from_each_with_object<'a>(
    source: &'a SourceFile,
    block: Node<'a>,
) -> Option<(Captures<'a>, String)> {
    ewo_call(source, block)?;
    let ([key_name, val_name], memo_name) = ewo_params(source, block)?;
    let body = block_body(block)?;
    let (index, right, _) = keyed_assignment(source, body, &memo_name)?;
    if !lvar_named(source, index, &key_name) {
        return None;
    }
    if lvar_named(source, right, &memo_name) {
        return None;
    }
    Some((
        Captures {
            transformed: val_name_text(&val_name),
            transforming: right,
            unchanged: index,
        },
        "each_with_object".to_string(),
    ))
}

fn val_name_text(val_name: &[u8]) -> String {
    String::from_utf8_lossy(val_name).into_owned()
}

/// each_with_object call with a hash argument and non-array receiver.
fn ewo_call<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<Node<'a>> {
    let call = block_call(block)?;
    if call_method_name(source, call) != Some(b"each_with_object") {
        return None;
    }
    let recv = call_receiver(call)?;
    if array_receiver(source, recv) {
        return None;
    }
    let args = argument_nodes(call);
    (args.len() == 1 && args[0].kind() == "hash").then_some(call)
}

/// `|(k, v), memo|` param names of an each_with_object block.
fn ewo_params<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<([Vec<u8>; 2], Vec<u8>)> {
    let (pair, memo) = destructured_params(block)?;
    let key_name = bytes_of(source, pair[0]).to_vec();
    let val_name = bytes_of(source, pair[1]).to_vec();
    let memo_name = bytes_of(source, memo).to_vec();
    Some(([key_name, val_name], memo_name))
}

/// `|(k, v), memo|` — destructured pair plus memo identifier.
fn destructured_params<'a>(block: Node<'a>) -> Option<([Node<'a>; 2], Node<'a>)> {
    let params = block_params(block)?;
    let mut cur = params.walk();
    let params_kids: Vec<Node<'_>> = params.named_children(&mut cur).collect();
    (params_kids.len() == 2).then(|| destructured_pair(params_kids[0], params_kids[1]))?
}

fn destructured_pair<'a>(wrapper: Node<'a>, memo: Node<'a>) -> Option<([Node<'a>; 2], Node<'a>)> {
    if wrapper.kind() != "destructured_parameter" || memo.kind() != "identifier" {
        return None;
    }
    let mut cur = wrapper.walk();
    let pair: Vec<Node<'_>> = wrapper
        .named_children(&mut cur)
        .filter(|a| a.kind() == "identifier")
        .collect();
    (pair.len() == 2).then(|| ([pair[0], pair[1]], memo))
}

fn block_params<'a>(block: Node<'a>) -> Option<Node<'a>> {
    block
        .children(&mut block.walk())
        .find(|c| c.kind() == "block_parameters")
}

/// `to_h { |k, v| [expr(k), v] }` (Ruby 2.6+).
pub(super) fn from_to_h<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<(Captures<'a>, String)> {
    let call = block_call(block)?;
    if call_method_name(source, call) != Some(b"to_h") {
        return None;
    }
    let Some(recv) = call_receiver(call) else {
        return None;
    };
    if array_receiver(source, recv) {
        return None;
    }
    let args = plain_params(source, block)?;
    let body = block_body(block)?;
    captures_from_pair(source, args[0], args[1], body, "to_h {...}")
}

/// `Hash[_map { |k, v| [expr(k), v] }]`.
pub(super) fn from_hash_brackets<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Captures<'a>, String)> {
    if node.kind() != "element_reference" {
        return None;
    }
    let object = node.child_by_field_name("object")?;
    if !is_hash_const(source, object) {
        return None;
    }
    let args = element_ref_args(node);
    if args.len() != 1 {
        return None;
    }
    let (block, _) = bracket_block(source, args[0])?;
    let (captures, _) = from_map_block(source, block)?;
    Some((captures, "Hash[_.map {...}]".to_string()))
}

/// `map`/`collect` call (with block) inside `Hash[...]`.
fn bracket_block<'a>(source: &'a SourceFile, inner: Node<'a>) -> Option<(Node<'a>, &'a [u8])> {
    if !matches!(inner.kind(), "call" | "command" | "command_call") {
        return None;
    }
    let block = inner.child_by_field_name("block")?;
    let method = call_method_name(source, inner)?;
    (method == b"map" || method == b"collect").then_some((block, method))
}

/// Shared `map { |k, v| [expr(k), v] }` block shape.
pub(super) fn from_map_block<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<(Captures<'a>, String)> {
    let call = block_call(block)?;
    let method = call_method_name(source, call)?;
    if method != b"map" && method != b"collect" {
        return None;
    }
    let Some(recv) = call_receiver(call) else {
        return None;
    };
    if array_receiver(source, recv) {
        return None;
    }
    let args = plain_params(source, block)?;
    let body = block_body(block)?;
    captures_from_pair(source, args[0], args[1], body, "map {...}.to_h")
}
