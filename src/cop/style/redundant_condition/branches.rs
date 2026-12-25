//! Branch access and predicate helpers for Style/RedundantCondition.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(crate) fn text<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    node_bytes(source, node)
}

pub(crate) fn src_of(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(text(source, node)).into_owned()
}

pub(crate) fn same_source(source: &SourceFile, a: Node<'_>, b: Node<'_>) -> bool {
    text(source, a) == text(source, b)
}

pub(crate) fn is_true_literal(node: Node<'_>) -> bool {
    node.kind() == "true"
}

pub(crate) fn is_call_like(node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command" | "command_call")
}

const DEFAULT_ALLOWED_METHODS: &[&str] = &["nonzero?"];

pub(crate) fn allowed_methods(config: &CopConfig) -> Vec<String> {
    config
        .options
        .get("AllowedMethods")
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_else(|| DEFAULT_ALLOWED_METHODS.iter().map(|s| s.to_string()).collect())
}

pub(crate) fn branches<'a>(
    source: &SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, Option<Node<'a>>)> {
    let condition = node.child_by_field_name("condition")?;
    let consequence = node.child_by_field_name("consequence")?;
    let _ = source;
    let consequence = unwrap_branch(consequence);
    let alternative = node.child_by_field_name("alternative").map(unwrap_branch);
    Some((condition, consequence, alternative))
}

/// `then`/`else` clause nodes are statement-list wrappers; a single-statement
/// wrapper corresponds to parser's bare branch expression.
pub(crate) fn unwrap_branch(node: Node<'_>) -> Node<'_> {
    if matches!(node.kind(), "then" | "else") {
        let mut cur = node.walk();
        let kids: Vec<_> = node.named_children(&mut cur).collect();
        if let [only] = kids.as_slice() {
            return *only;
        }
    }
    node
}

pub(crate) fn parenthesized_call(node: Node<'_>) -> bool {
    node.child_by_field_name("arguments")
        .map(|args| {
            let mut cur = args.walk();
            args.children(&mut cur)
                .any(|c| !c.is_named() && c.kind() == "(")
        })
        .unwrap_or(false)
}

pub(crate) fn single_arg_method(source: &SourceFile, node: Node<'_>) -> bool {
    if !is_call_like(node) || argument_nodes(node).len() != 1 {
        return false;
    }
    call_method_name(source, node) != Some(b"[]")
}

pub(crate) fn same_method(source: &SourceFile, a: Node<'_>, b: Node<'_>) -> bool {
    call_method_name(source, a) == call_method_name(source, b)
        && match (call_receiver(a), call_receiver(b)) {
            (Some(ra), Some(rb)) => same_source(source, ra, rb),
            (None, None) => true,
            _ => false,
        }
}

pub(crate) fn branches_have_method(source: &SourceFile, if_br: Node<'_>, else_br: Node<'_>) -> bool {
    single_arg_method(source, if_br)
        && single_arg_method(source, else_br)
        && same_method(source, if_br, else_br)
}

fn var_assign_name<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let left = node.child_by_field_name("left")?;
    match left.kind() {
        "identifier" | "instance_variable" | "class_variable" | "global_variable" => {
            Some(text(source, left))
        }
        _ => None,
    }
}

pub(crate) fn branches_have_assignment(
    source: &SourceFile,
    if_br: Node<'_>,
    else_br: Node<'_>,
) -> bool {
    if if_br.kind() != "assignment" || else_br.kind() != "assignment" {
        return false;
    }
    match (var_assign_name(source, if_br), var_assign_name(source, else_br)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

pub(crate) fn predicate_condition(
    source: &SourceFile,
    condition: Node<'_>,
    config: &CopConfig,
) -> bool {
    if !is_call_like(condition) {
        return false;
    }
    let name = match call_method_name(source, condition) {
        Some(n) => n.to_vec(),
        None => return false,
    };
    ends_with_predicate_marker(&name) && !method_is_allowed(source, condition, config)
}

fn ends_with_predicate_marker(name: &[u8]) -> bool {
    matches!(name.last(), Some(b'?' | b'!'))
}

fn method_is_allowed(source: &SourceFile, condition: Node<'_>, config: &CopConfig) -> bool {
    let name = call_method_name(source, condition).unwrap_or(b"");
    let name_str = String::from_utf8_lossy(name).into_owned();
    allowed_methods(config).iter().any(|m| m == &name_str)
}

pub(crate) fn plain_if(_source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "if" && {
        let mut cur = node.walk();
        node.children(&mut cur)
            .any(|c| !c.is_named() && c.kind() == "end")
    }
}

pub(crate) fn is_hash_key_access(node: Node<'_>) -> bool {
    node.kind() == "element_reference"
}

pub(crate) fn is_hash_key_assignment(node: Node<'_>) -> bool {
    node.kind() == "assignment"
        && node
            .child_by_field_name("left")
            .is_some_and(is_hash_key_access)
}

/// `else` holding another whole conditional can never be the `||` RHS.
pub(crate) fn branch_is_nested_control(node: &Node<'_>) -> bool {
    matches!(node.kind(), "if" | "elsif" | "unless" | "else")
}
