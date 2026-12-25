//! Manipulation-shape detection for `errors` hash-style access.

use tree_sitter::Node;

use super::{send_method, send_receiver};
use crate::cop::shared::{call_method_name, node_bytes};
use crate::parse::source::SourceFile;

const MANIPULATIVE: &[&[u8]] = &[
    b"<<",
    b"append",
    b"clear",
    b"collect!",
    b"compact!",
    b"concat",
    b"delete",
    b"delete_at",
    b"delete_if",
    b"drop",
    b"drop_while",
    b"fill",
    b"filter!",
    b"keep_if",
    b"flatten!",
    b"insert",
    b"map!",
    b"pop",
    b"prepend",
    b"push",
    b"reject!",
    b"replace",
    b"reverse!",
    b"rotate!",
    b"select!",
    b"shift",
    b"shuffle!",
    b"slice!",
    b"sort!",
    b"sort_by!",
    b"uniq!",
    b"unshift",
];

const INCOMPATIBLE: &[&[u8]] = &[b"keys", b"values", b"to_h", b"to_xml"];

/// The identifier names the `errors` local (assignment target or parameter).
fn is_errors_name(source: &SourceFile, node: Option<Node<'_>>) -> bool {
    node.is_some_and(|n| n.kind() == "identifier" && node_bytes(source, n) == b"errors")
}

/// This node itself binds `errors`: an assignment target closing before
/// `before` (RuboCop flags lvars textually), or a scope parameter.
fn binds_local(source: &SourceFile, n: Node<'_>, before: usize) -> bool {
    match n.kind() {
        "assignment" | "operator_assignment" => {
            n.end_byte() <= before && is_errors_name(source, n.child_by_field_name("left"))
        }
        "method_parameters" | "block_parameters" => {
            let mut cur = n.walk();
            n.children(&mut cur).any(|p| is_errors_name(source, Some(p)))
        }
        _ => false,
    }
}

/// `errors` bound as a local anywhere in this scope.
fn binds_errors(source: &SourceFile, scope: Node<'_>, before: usize) -> bool {
    let mut stack: Vec<Node<'_>> = {
        let mut cur = scope.walk();
        scope.children(&mut cur).collect()
    };
    while let Some(n) = stack.pop() {
        if binds_local(source, n, before) {
            return true;
        }
        let mut cur = n.walk();
        stack.extend(n.children(&mut cur));
    }
    false
}

/// RuboCop parses a bound `errors` identifier as `lvar`, which never matches
/// its matcher. Blocks see outer locals, defs/classes do not.
fn is_lvar_binding(source: &SourceFile, node: Node<'_>) -> bool {
    let before = node.start_byte();
    let mut s = node;
    while let Some(p) = s.parent() {
        if matches!(
            p.kind(),
            "method" | "singleton_method" | "class" | "singleton_class" | "module" | "s_class"
        ) {
            return binds_errors(source, p, before);
        }
        if matches!(p.kind(), "block" | "do_block") && binds_errors(source, p, before) {
            return true;
        }
        s = p;
    }
    binds_errors(source, s, before)
}

/// The `errors`-yielding expression: `<recv>.errors` call whose receiver is a
/// `send`/ivar/lvar. Bare `errors` is a no-receiver call only inside model
/// files (`nil` receiver); a local-variable binding never matches.
fn errors_recv(source: &SourceFile, node: Node<'_>, inside_model: bool) -> bool {
    match node.kind() {
        "identifier" => {
            inside_model
                && node_bytes(source, node) == b"errors"
                && !is_lvar_binding(source, node)
        }
        "call" => {
            if send_method(source, node) != Some(b"errors") {
                return false;
            }
            match send_receiver(node) {
                Some(recv) => matches!(recv.kind(), "identifier" | "call" | "instance_variable"),
                None => inside_model,
            }
        }
        _ => false,
    }
}

/// `errors[...]` element reference.
fn errors_index(source: &SourceFile, node: Node<'_>, inside_model: bool) -> bool {
    node.kind() == "element_reference"
        && node
            .child_by_field_name("object")
            .is_some_and(|obj| errors_recv(source, obj, inside_model))
}

/// `errors.messages[...]` / `errors.details[...]`.
fn messages_details_index(source: &SourceFile, node: Node<'_>, inside_model: bool) -> bool {
    if node.kind() != "element_reference" {
        return false;
    }
    let chain = match node.child_by_field_name("object") {
        Some(c) => c,
        None => return false,
    };
    if !matches!(
        send_method(source, chain),
        Some(b"messages") | Some(b"details")
    ) {
        return false;
    }
    match send_receiver(chain) {
        Some(recv) => errors_recv(source, recv, inside_model),
        None => false,
    }
}

fn manipulation_method<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let method = match node.kind() {
        "call" => call_method_name(source, node)?,
        "binary" => {
            let op = node.child_by_field_name("operator")?;
            node_bytes(source, op)
        }
        _ => return None,
    };
    if MANIPULATIVE.iter().any(|m| *m == method) {
        return Some(method);
    }
    None
}

/// Receiver/left operand of a call or binary manipulation node.
fn manipulation_receiver<'a>(node: Node<'a>) -> Option<Node<'a>> {
    match node.kind() {
        "call" => node.child_by_field_name("receiver"),
        "binary" => node.child_by_field_name("left"),
        _ => None,
    }
}

/// Root manipulation on errors/messages-details index: `<<`, `clear`, ...
fn manipulation_on_index<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    inside_model: bool,
) -> Option<&'a [u8]> {
    let method = manipulation_method(source, node)?;
    let receiver = manipulation_receiver(node)?;
    (errors_index(source, receiver, inside_model)
        || messages_details_index(source, receiver, inside_model))
    .then_some(method)
}

/// `errors[:k] = v` / `errors.messages[:k] = v`.
fn errors_assignment<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    inside_model: bool,
) -> Option<&'static [u8]> {
    if node.kind() != "assignment" {
        return None;
    }
    let left = node.child_by_field_name("left")?;
    if left.kind() != "element_reference" {
        return None;
    }
    let chain = left.child_by_field_name("object")?;
    if errors_recv(source, chain, inside_model) {
        return Some(b"[]=");
    }
    (matches!(
        send_method(source, chain),
        Some(b"messages") | Some(b"details")
    ) && errors_recv(source, send_receiver(chain)?, inside_model))
    .then_some(b"[]=")
}

/// `errors.keys` / `errors.values` / `errors.to_h` / `errors.to_xml`.
fn incompatible_call<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    inside_model: bool,
) -> Option<&'a [u8]> {
    if node.kind() != "call" {
        return None;
    }
    let method = call_method_name(source, node)?;
    if !INCOMPATIBLE.iter().any(|m| *m == method) {
        return None;
    }
    errors_recv(source, node.child_by_field_name("receiver")?, inside_model).then_some(method)
}

/// Method of the matched hash-style errors manipulation, if any.
pub(super) fn matched_node<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    inside_model: bool,
) -> Option<&'a [u8]> {
    // root_manipulation / messages_details_manipulation (`<<`, `clear`, ...).
    if let Some(method) = manipulation_on_index(source, node, inside_model) {
        return Some(method);
    }
    // `errors[:k] = v` / `errors.messages[:k] = v`.
    if let Some(method) = errors_assignment(source, node, inside_model) {
        return Some(method);
    }
    // `errors.keys` / `errors.values` / `errors.to_h` / `errors.to_xml`.
    incompatible_call(source, node, inside_model)
}
