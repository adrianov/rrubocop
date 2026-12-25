//! Send-side argument matching for Lint/ToEnumArguments: which declared
//! parameter each `to_enum`/`enum_for` argument covers, and how many
//! positional slots it consumes.

use tree_sitter::Node;

use super::params::{DefArg, DefParam};
use crate::cop::shared::{node_bytes, node_text};
use crate::parse::source::SourceFile;

/// Consecutive `pair` arguments (plus any braced hash) starting at `index`
/// form parser-gem's implicit kwarg hash.
fn pairs_from<'a>(args: &[Node<'a>], index: usize) -> Vec<Node<'a>> {
    let mut out = Vec::new();
    for arg in &args[index.min(args.len())..] {
        if arg.kind() == "pair" {
            out.push(*arg);
        } else if arg.kind() == "hash" {
            let mut cur = arg.walk();
            out.extend(arg.named_children(&mut cur).filter(|c| c.kind() == "pair"));
        } else {
            break;
        }
    }
    out
}

fn keyword_passes(
    source: &SourceFile,
    arg: &DefParam,
    send_args: &[Node<'_>],
    index: usize,
) -> bool {
    pairs_from(send_args, index).iter().any(|pair| {
        let Some(key) = pair.child_by_field_name("key") else {
            return false;
        };
        let Some(value) = pair.child_by_field_name("value") else {
            return false;
        };
        key.kind() == "hash_key_symbol"
            && node_bytes(source, key) == arg.name.as_bytes()
            && value.kind() == "identifier"
            && node_bytes(source, value) == arg.name.as_bytes()
    })
}

pub(super) fn argument_passes(
    source: &SourceFile,
    arg: &DefParam,
    send_args: &[Node<'_>],
    index: usize,
) -> (bool, usize) {
    let send_arg = send_args.get(index).copied();
    let advance = usize::from(matches!(
        arg.kind,
        DefArg::Arg | DefArg::Restarg | DefArg::Optarg
    ));
    let ok = match (arg.kind, send_arg) {
        (_, None) => false,
        (DefArg::Arg | DefArg::Optarg, Some(a)) => name_passes(source, arg, a),
        (DefArg::Restarg, Some(a)) => splat_passes(source, arg, a),
        (DefArg::Kwarg, _) => keyword_passes(source, arg, send_args, index),
        (DefArg::Kwrestarg, _) => trailing_passes(source, send_args, index, arg),
        (DefArg::ForwardArg, _) => trailing_exists(send_args, index),
    };
    (ok, advance)
}

fn name_passes(source: &SourceFile, arg: &DefParam, passed: Node<'_>) -> bool {
    passed.kind() == "identifier" && node_bytes(source, passed) == arg.name.as_bytes()
}

fn splat_passes(source: &SourceFile, arg: &DefParam, passed: Node<'_>) -> bool {
    passed.kind() == "splat_argument" && node_text(source, passed) == arg.source
}

/// Kwrestarg pass: any later `**value` carrying the declared name.
fn trailing_passes(
    source: &SourceFile,
    send_args: &[Node<'_>],
    index: usize,
    arg: &DefParam,
) -> bool {
    send_args[index.min(send_args.len())..]
        .iter()
        .any(|a| a.kind() == "hash_splat_argument" && node_text(source, *a) == arg.source)
}

fn trailing_exists(send_args: &[Node<'_>], index: usize) -> bool {
    send_args[index.min(send_args.len())..]
        .iter()
        .any(|a| a.kind() == "forward_argument")
}

/// First argument must be `__method__`/`__callee__` or the method-name symbol.
pub(super) fn name_arg_matches(
    source: &SourceFile,
    name_arg: Option<Node<'_>>,
    def_name: &str,
) -> bool {
    match name_arg {
        Some(a) if a.kind() == "identifier" => {
            let text = node_bytes(source, a);
            text == b"__method__" || text == b"__callee__"
        }
        Some(a) if a.kind() == "simple_symbol" => {
            &node_bytes(source, a)[1..] == def_name.as_bytes()
        }
        _ => false,
    }
}
