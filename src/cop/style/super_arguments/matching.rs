//! Super-argument collection and identical-signature matching for SuperArguments.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, node_bytes};
use crate::parse::source::SourceFile;

use super::BLOCK_KINDS;
use super::params::{
    Param, def_parameters, leftovers_block_only, matching_message, param_name, params_match,
    size_matches,
};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Arg {
    Lvar(Vec<u8>),
    Splat(Option<Vec<u8>>),
    KwSplat(Option<Vec<u8>>),
    KwPair(Vec<u8>, Vec<u8>),
    BlockPass(Option<Vec<u8>>),
    Forwarded,
}

/// Explicit block attached to the `super` send itself.
fn block_sends_to_super(call: Node<'_>) -> bool {
    let mut cur = call.walk();
    call.children(&mut cur)
        .any(|c| BLOCK_KINDS.contains(&c.kind()))
}

/// Flattened pairs of an unbraced hash literal argument.
fn push_hash_pairs(source: &SourceFile, arg: Node<'_>, args: &mut Vec<Arg>) {
    let mut inner = arg.walk();
    for pair in arg.children(&mut inner).filter(|p| p.is_named()) {
        if let Some(arg) = single_arg(source, pair) {
            args.push(arg);
        }
    }
}

fn arg_list_child(source: &SourceFile, child: Node<'_>, args: &mut Vec<Arg>) {
    let mut inner = child.walk();
    for arg in child.children(&mut inner).filter(|a| a.is_named()) {
        if arg.kind() == "hash" && node_bytes(source, arg).first() != Some(&b'{') {
            push_hash_pairs(source, arg, args);
        } else if let Some(arg) = single_arg(source, arg) {
            args.push(arg);
        }
    }
}

/// Super arguments; an unbraced hash literal is flattened into its pairs.
fn super_arg_list(source: &SourceFile, node: Node<'_>) -> Vec<Arg> {
    let mut args = Vec::new();
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        match child.kind() {
            "argument_list" | "parenthesized_arguments" => arg_list_child(source, child, &mut args),
            k if BLOCK_KINDS.contains(&k) => {}
            _ => {
                if let Some(arg) = single_arg(source, child) {
                    args.push(arg);
                }
            }
        }
    }
    args
}

/// `pair` argument: `(key: value)`.
fn pair_arg(source: &SourceFile, node: Node<'_>) -> Option<Arg> {
    let key = node.child_by_field_name("key")?;
    let value = node.child_by_field_name("value")?;
    Some(Arg::KwPair(
        node_bytes(source, key).to_vec(),
        node_bytes(source, value).to_vec(),
    ))
}

fn lvar_arg(source: &SourceFile, node: Node<'_>) -> Arg {
    Arg::Lvar(node_bytes(source, node).to_vec())
}

fn single_arg(source: &SourceFile, node: Node<'_>) -> Option<Arg> {
    match node.kind() {
        "identifier" => Some(lvar_arg(source, node)),
        "splat_argument" => Some(Arg::Splat(param_name(source, node))),
        "hash_splat_argument" => Some(Arg::KwSplat(param_name(source, node))),
        "pair" => pair_arg(source, node),
        "block_argument" => Some(Arg::BlockPass(param_name(source, node))),
        "forward_argument" => Some(Arg::Forwarded),
        _ => None,
    }
}

/// `arguments_identical?` plus the message size decision.
pub(super) fn matching(
    source: &SourceFile,
    call: Node<'_>,
    def: Node<'_>,
) -> Option<(&'static str, usize, usize)> {
    if call_method_name(source, call) != Some(b"super") {
        return None;
    }
    // Bare `super` (zsuper, with or without a block) never receives an
    // offense; only `super(…)` forms are compared.
    if call.child_by_field_name("arguments").is_none() {
        return None;
    }
    let def_params: Vec<Param> = def_parameters(source, def);
    let super_args = super_arg_list(source, call);
    let attached_block = block_sends_to_super(call);
    let identical = size_matches(&def_params, &super_args, attached_block)
        && params_match(source, def, &def_params, &super_args, attached_block)
        && leftovers_block_only(&def_params, &super_args);
    if !identical {
        return None;
    }
    Some((
        matching_message(&def_params, &super_args),
        call.start_byte(),
        call.end_byte(),
    ))
}
