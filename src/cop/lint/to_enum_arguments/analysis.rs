//! Declared-parameter model and send-side argument matching for
//! Lint/ToEnumArguments: which declared parameter each
//! `to_enum`/`enum_for` argument covers, and how many positional slots it
//! consumes.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::parse::source::SourceFile;

#[derive(Clone, Copy, PartialEq, Eq)]
enum DefArg {
    Arg,
    Restarg,
    Optarg,
    Kwarg,
    Kwrestarg,
    ForwardArg,
}

pub(super) struct DefParam {
    kind: DefArg,
    name: String,
    source: String,
}

fn ident_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    node.child_by_field_name("name")
        .filter(|n| n.kind() == "identifier")
        .map(|n| node_text(source, n))
        .or_else(|| {
            let mut cur = node.walk();
            node.children(&mut cur)
                .find(|c| c.kind() == "identifier")
                .map(|n| node_text(source, n))
        })
}

pub(super) fn def_params(source: &SourceFile, def_node: Node<'_>) -> Vec<DefParam> {
    let Some(container) = def_node.child_by_field_name("parameters") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut cur = container.walk();
    for child in container.named_children(&mut cur) {
        if let Some(param) = def_param(source, child) {
            out.push(param);
        }
    }
    out
}

fn def_param(source: &SourceFile, child: Node<'_>) -> Option<DefParam> {
    let source_text = node_text(source, child);
    match child.kind() {
        "identifier" => Some(DefParam {
            kind: DefArg::Arg,
            name: source_text.clone(),
            source: source_text,
        }),
        "optional_parameter"
        | "keyword_parameter"
        | "splat_parameter"
        | "hash_splat_parameter"
        | "forward_parameter" => {
            let name = ident_name(source, child).unwrap_or_default();
            if name.is_empty() {
                return None;
            }
            Some(DefParam {
                kind: def_arg_kind(child.kind()),
                name,
                source: source_text,
            })
        }
        // block arguments are not checked
        _ => None,
    }
}

fn def_arg_kind(kind: &str) -> DefArg {
    match kind {
        "optional_parameter" => DefArg::Optarg,
        "keyword_parameter" => DefArg::Kwarg,
        "splat_parameter" => DefArg::Restarg,
        "hash_splat_parameter" => DefArg::Kwrestarg,
        _ => DefArg::ForwardArg,
    }
}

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
