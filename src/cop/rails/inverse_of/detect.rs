//! Detect associations that need an explicit `:inverse_of`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

use super::options::{
    any_opt, node_has_splat, pair_nil_inverse, pair_set_inverse, push_pairs,
};

pub(super) const ASSOC: &[&[u8]] = &[b"has_many", b"has_one", b"belongs_to"];

const SPECIFY_MSG: &str = "Specify an `:inverse_of` option.";
const NIL_MSG: &str =
    "You specified `inverse_of: nil`, you probably meant to use `inverse_of: false`.";

fn arg_options<'a>(args: &[Node<'a>]) -> Vec<Node<'a>> {
    let mut out = Vec::new();
    for arg in args {
        push_pairs(*arg, &mut out);
    }
    out
}

fn is_scope_arg(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() == "lambda" {
        return true;
    }
    // RuboCop `block_type?`: `lambda { }` / `proc { }` as the scope argument.
    matches!(node.kind(), "call" | "command")
        && matches!(call_method_name(source, node), Some(b"lambda" | b"proc"))
        && node.child_by_field_name("block").is_some()
}

fn has_scope(source: &SourceFile, args: &[Node<'_>]) -> bool {
    args.iter().any(|a| is_scope_arg(source, *a))
}

fn has_splat(args: &[Node<'_>]) -> bool {
    args.iter().any(|a| node_has_splat(*a))
}

fn ignores_inverse(source: &SourceFile, opts: &[Node<'_>]) -> bool {
    any_opt(source, opts, b"through") || any_opt(source, opts, b"polymorphic")
}

fn needs_inverse(source: &SourceFile, opts: &[Node<'_>], rails: f64) -> bool {
    let required =
        any_opt(source, opts, b"conditions") || any_opt(source, opts, b"foreign_key");
    if rails >= 5.2 {
        return required;
    }
    required || any_opt(source, opts, b"as")
}

fn block_param_name<'a>(source: &'a SourceFile, block: Node<'_>) -> Option<&'a [u8]> {
    let params = block.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    params
        .named_children(&mut cur)
        .find(|n| n.kind() == "identifier")
        .map(|n| node_bytes(source, n))
}

fn recv_name<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let recv = call_receiver(node)?;
    (recv.kind() == "identifier").then(|| node_bytes(source, recv))
}

fn same_with_options_ctx(source: &SourceFile, block: Node<'_>, assoc: Node<'_>) -> bool {
    match (block_param_name(source, block), recv_name(source, assoc)) {
        (None, None) => true,
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

fn with_options_call<'a>(source: &SourceFile, block: Node<'a>) -> Option<Node<'a>> {
    let parent = block.parent()?;
    (call_method_name(source, parent) == Some(b"with_options")).then_some(parent)
}

fn collect_with_options<'a>(source: &SourceFile, assoc: Node<'a>, out: &mut Vec<Node<'a>>) {
    let mut cur = assoc.parent();
    while let Some(n) = cur {
        if matches!(n.kind(), "do_block" | "block")
            && let Some(call) = with_options_call(source, n)
            && same_with_options_ctx(source, n, assoc)
        {
            for arg in argument_nodes(call) {
                push_pairs(arg, out);
            }
        }
        cur = n.parent();
    }
}

fn rest_args(node: Node<'_>) -> Vec<Node<'_>> {
    let args = argument_nodes(node);
    if args.is_empty() {
        return args;
    }
    args[1..].to_vec()
}

fn all_options<'a>(source: &SourceFile, node: Node<'a>, args: &[Node<'a>]) -> Vec<Node<'a>> {
    let mut opts = arg_options(args);
    collect_with_options(source, node, &mut opts);
    opts
}

fn requires_inverse(
    source: &SourceFile,
    args: &[Node<'_>],
    opts: &[Node<'_>],
    config: &CopConfig,
) -> bool {
    let scope = !config.get_bool("IgnoreScopes", false) && has_scope(source, args);
    scope || needs_inverse(source, opts, config.get_f64("TargetRailsVersion", 5.0))
}

fn skip_report(source: &SourceFile, args: &[Node<'_>], opts: &[Node<'_>]) -> bool {
    ignores_inverse(source, opts)
        || opts.iter().any(|p| pair_set_inverse(source, *p))
        || (has_splat(args) && !opts.iter().any(|p| pair_nil_inverse(source, *p)))
}

fn offense_message(source: &SourceFile, opts: &[Node<'_>]) -> &'static str {
    if opts.iter().any(|p| pair_nil_inverse(source, *p)) {
        NIL_MSG
    } else {
        SPECIFY_MSG
    }
}

pub(super) fn should_report(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<&'static str> {
    if !call_method_name(source, node).is_some_and(|n| ASSOC.contains(&n)) {
        return None;
    }
    let args = rest_args(node);
    let opts = all_options(source, node, &args);
    if skip_report(source, &args, &opts) || !requires_inverse(source, &args, &opts, config) {
        return None;
    }
    Some(offense_message(source, &opts))
}
