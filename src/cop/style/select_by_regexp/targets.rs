//! Hash-creating receiver detection and regexp-match body detection for
//! SelectByRegexp.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

use super::{block_param_name, const_named_cbase, is_lvar, is_regex};

fn direct_hash_call(source: &SourceFile, node: Node<'_>) -> bool {
    let method = call_method_name(source, node);
    if let Some(recv) = call_receiver(node) {
        if const_named_cbase(source, recv, b"Hash")
            && (method == Some(b"new") || method == Some(b"[]"))
        {
            return true;
        }
    }
    method == Some(b"to_h") || method == Some(b"to_hash")
}

fn call_receiver_block_call<'a>(block: Node<'a>) -> Option<Node<'a>> {
    let mut cur = block.walk();
    block
        .children(&mut cur)
        .find(|c| matches!(c.kind(), "call" | "command"))
}

/// `Hash.new { … }` — only the block-wrapped `Hash.new` form counts.
fn block_hash_new(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(call) = call_receiver_block_call(node) else {
        return false;
    };
    let method = call_method_name(source, call);
    call_receiver(call).is_some_and(|recv| const_named_cbase(source, recv, b"Hash"))
        && method == Some(b"new")
}

pub(super) fn creates_hash(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() == "hash" {
        return true;
    }
    if matches!(node.kind(), "call" | "command") {
        return direct_hash_call(source, node);
    }
    if node.kind() == "block" || node.kind() == "do_block" {
        return block_hash_new(source, node);
    }
    false
}

fn numblock_it_ref(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "identifier" && matches!(node_bytes(source, node), b"_1" | b"it")
}
fn var_ref(source: &SourceFile, var: Node<'_>, names: &[Vec<u8>]) -> bool {
    is_lvar(source, var, names) || numblock_it_ref(source, var)
}

fn regexp_side<'a>(
    source: &'a SourceFile,
    left: Node<'a>,
    right: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    if is_regex(source, left) {
        Some((left, right))
    } else if is_regex(source, right) {
        Some((right, left))
    } else {
        None
    }
}

/// `=~`/`!~` parse as `binary` nodes, not calls.
fn match_operator<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    if node.kind() != "binary" {
        return None;
    }
    let mut cur = node.walk();
    let op = node
        .children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))?;
    matches!(op, b"=~" | b"!~").then_some(op)
}

/// Binary `~/`/`!~` against the block variable: `(regex, opposite)`.
fn operator_regexp<'a>(
    source: &'a SourceFile,
    body: Node<'a>,
    names: &[Vec<u8>],
) -> Option<(Node<'a>, bool)> {
    let op = match_operator(source, body)?;
    let left = body.child_by_field_name("left")?;
    let right = body.child_by_field_name("right")?;
    let (regex, var) = regexp_side(source, left, right)?;
    var_ref(source, var, names).then_some((regex, op == b"!~"))
}

/// `match?(/re/, var)` receiver-or-argument form.
fn match_question_regexp<'a>(
    source: &'a SourceFile,
    body: Node<'a>,
    names: &[Vec<u8>],
) -> Option<(Node<'a>, bool)> {
    // Bare `match?(/re/)` is not tied to the block variable.
    let receiver = call_receiver(body)?;
    let args = argument_nodes(body);
    let [arg] = args.as_slice() else {
        return None;
    };
    if is_regex(source, receiver) && var_ref(source, *arg, names) {
        return Some((receiver, false));
    }
    if is_regex(source, *arg) && var_ref(source, receiver, names) {
        return Some((*arg, false));
    }
    None
}

/// Body shape: `x.match?(/re/)`, `/re/.match?(x)`, `x =~ /re/`, `/re/ =~ x`,
/// `x !~ /re/` — with the regexp on one side and the block variable on the other.
/// Returns `(regexp_node, opposite)`.
pub(super) fn regexp_body<'a>(
    source: &'a SourceFile,
    body: Node<'a>,
    names: &[Vec<u8>],
) -> Option<(Node<'a>, bool)> {
    if match_operator(source, body).is_some() {
        return operator_regexp(source, body, names);
    }
    if call_method_name(source, body) == Some(b"match?") {
        return match_question_regexp(source, body, names);
    }
    None
}

/// Candidate names the body may reference: the sole declared parameter, or
/// the implicit `_1`/`it` for parameter-less blocks.
pub(super) fn candidate_names(source: &SourceFile, block: Node<'_>) -> Vec<Vec<u8>> {
    match block_param_name(source, block) {
        Some(name) => vec![name],
        None => vec![b"_1".to_vec(), b"it".to_vec()],
    }
}
