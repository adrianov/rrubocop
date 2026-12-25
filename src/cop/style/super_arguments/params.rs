//! Def-parameter side of SuperArguments matching.

use tree_sitter::Node;

use crate::cop::shared::{for_each_descendant, node_bytes};
use crate::parse::source::SourceFile;

use super::matching::Arg;
use super::{MSG, MSG_INLINE_BLOCK};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Param {
    Local(Vec<u8>),
    Rest(Option<Vec<u8>>),
    Kw(Vec<u8>),
    KwRest(Option<Vec<u8>>),
    Block(Option<Vec<u8>>),
    Forward,
}

/// The first named identifier child's bytes (splat/block param names).
pub(super) fn param_name(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    node.named_child(0)
        .filter(|c| c.kind() == "identifier")
        .map(|c| node_bytes(source, c).to_vec())
}

fn parameter(source: &SourceFile, node: Node<'_>) -> Option<Param> {
    let name = param_name(source, node);
    Some(match node.kind() {
        "identifier" => Param::Local(node_bytes(source, node).to_vec()),
        "optional_parameter" => Param::Local(name?),
        "splat_parameter" => Param::Rest(name),
        "keyword_parameter" => Param::Kw(name?),
        "hash_splat_parameter" => Param::KwRest(name),
        "block_parameter" => Param::Block(name),
        "forward_parameter" => Param::Forward,
        _ => return None,
    })
}

pub(super) fn def_parameters(source: &SourceFile, def: Node<'_>) -> Vec<Param> {
    let Some(params) = def.child_by_field_name("parameters") else {
        return Vec::new();
    };
    let mut cur = params.walk();
    params
        .children(&mut cur)
        .filter_map(|c| parameter(source, c))
        .collect()
}

fn has_block_param(def_params: &[Param]) -> bool {
    def_params.iter().any(|p| matches!(p, Param::Block(_)))
}

/// Assignments to the block name anywhere in the def (`lvasgn`/`or_asgn`).
fn block_name_reassigned(source: &SourceFile, def: Node<'_>, name: &[u8]) -> bool {
    let mut reassigned = false;
    for_each_descendant(def, |node| {
        if matches!(node.kind(), "assignment" | "operator_assignment") {
            if let Some(left) = node.child_by_field_name("left") {
                if left.kind() == "identifier" && node_bytes(source, left) == name {
                    reassigned = true;
                }
            }
        }
    });
    reassigned
}

fn block_pass_matches(
    source: &SourceFile,
    def: Node<'_>,
    def_name: &Option<Vec<u8>>,
    arg_name: &Option<Vec<u8>>,
) -> bool {
    match (def_name, arg_name) {
        (None, None) => true,
        (Some(defn), Some(argn)) => defn == argn && !block_name_reassigned(source, def, argn),
        _ => false,
    }
}

pub(super) fn param_matches(
    source: &SourceFile,
    def: Node<'_>,
    param: &Param,
    arg: &Arg,
    attached_block: bool,
) -> bool {
    match param {
        Param::Local(name) => matches!(arg, Arg::Lvar(arg_name) if arg_name == name),
        Param::Rest(name) => {
            matches!(arg, Arg::Splat(arg_name) if arg_name.as_deref() == name.as_deref())
        }
        Param::Kw(name) => matches!(arg, Arg::KwPair(key, value) if key == name && value == name),
        Param::KwRest(name) => {
            matches!(arg, Arg::KwSplat(arg_name) if arg_name.as_deref() == name.as_deref())
        }
        Param::Block(_) if attached_block => true,
        Param::Block(def_name) => match arg {
            Arg::BlockPass(arg_name) => block_pass_matches(source, def, def_name, arg_name),
            _ => false,
        },
        Param::Forward => matches!(arg, Arg::Forwarded),
    }
}

pub(super) fn params_match(
    source: &SourceFile,
    def: Node<'_>,
    def_params: &[Param],
    super_args: &[Arg],
    attached_block: bool,
) -> bool {
    def_params
        .iter()
        .zip(super_args.iter())
        .all(|(param, arg)| param_matches(source, def, param, arg, attached_block))
}

/// Size check: def param count (block arg ignored when the block goes
/// straight to super) vs super args.
pub(super) fn size_matches(def_params: &[Param], super_args: &[Arg], attached_block: bool) -> bool {
    let def_size = def_params.len() - usize::from(has_block_param(def_params) && attached_block);
    def_size == super_args.len()
}

/// Extra def params pair with nothing: only block args may remain.
pub(super) fn leftovers_block_only(def_params: &[Param], super_args: &[Arg]) -> bool {
    super_args.len() >= def_params.len()
        || def_params[super_args.len()..]
            .iter()
            .all(|p| matches!(p, Param::Block(_)))
}

pub(super) fn matching_message(def_params: &[Param], super_args: &[Arg]) -> &'static str {
    if def_params.len() == super_args.len() {
        MSG
    } else {
        MSG_INLINE_BLOCK
    }
}
