//! rubocop-ast `Node#pure?` and `Node#value_used?` over tree-sitter nodes.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

use super::util::binary_op;

const SEQUENCES: &[&str] = &[
    "block_body",
    "body_statement",
    "then",
    "else",
    "do",
    "begin",
    "parenthesized_statements",
];
const CONDITIONALS: &[&str] = &[
    "if",
    "unless",
    "elsif",
    "conditional",
    "if_modifier",
    "unless_modifier",
];
const LOOPS: &[&str] = &["while", "until", "while_modifier", "until_modifier"];
const TRANSPARENT: &[&str] = &["array", "hash", "pair", "range", "when"];

fn statements(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .collect()
}

fn is_field(parent: Node<'_>, field: &str, node: Node<'_>) -> bool {
    parent
        .child_by_field_name(field)
        .is_some_and(|f| f.id() == node.id())
}

const ASSIGN_PARENTS: &[&str] = &[
    "left_assignment_list",
    "destructured_left_assignment",
    "rest_assignment",
    "exception_variable",
];
const PARAM_PARENTS: &[&str] = &[
    "method_parameters",
    "parameters",
    "block_parameters",
    "lambda_parameters",
    "destructured_parameter",
];
const NAMED_PARAMS: &[&str] = &[
    "optional_parameter",
    "keyword_parameter",
    "splat_parameter",
    "hash_splat_parameter",
    "block_parameter",
];

/// `ident` is the target of an assignment (`lvasgn`).
pub fn assigns_name(ident: Node<'_>) -> bool {
    let Some(parent) = ident.parent() else {
        return false;
    };
    let kind = parent.kind();
    ASSIGN_PARENTS.contains(&kind)
        || (matches!(kind, "assignment" | "operator_assignment") && is_field(parent, "left", ident))
}

/// `ident` introduces a local variable (assignment target or parameter).
fn binds_name(ident: Node<'_>) -> bool {
    let Some(parent) = ident.parent() else {
        return false;
    };
    let kind = parent.kind();
    assigns_name(ident)
        || PARAM_PARENTS.contains(&kind)
        || (NAMED_PARAMS.contains(&kind) && is_field(parent, "name", ident))
}

fn scope_root(node: Node<'_>) -> Node<'_> {
    let mut cur = node;
    while let Some(parent) = cur.parent() {
        cur = parent;
        if matches!(cur.kind(), "method" | "singleton_method" | "class" | "module") {
            break;
        }
    }
    cur
}

fn local_var(source: &SourceFile, ident: Node<'_>) -> bool {
    let name = node_bytes(source, ident);
    let mut found = false;
    crate::cop::shared::for_each_descendant(scope_root(ident), |n| {
        found |= n.kind() == "identifier"
            && n.start_byte() < ident.start_byte()
            && node_bytes(source, n) == name
            && binds_name(n);
    });
    found
}

const LEAVES: &[&str] = &[
    "constant",
    "scope_resolution",
    "class_variable",
    "global_variable",
    "instance_variable",
    "integer",
    "float",
    "nil",
    "true",
    "false",
    "simple_symbol",
    "hash_key_symbol",
    "string_content",
    "escape_sequence",
];
const GROUPS: &[&str] = &[
    "string",
    "interpolation",
    "array",
    "hash",
    "pair",
    "range",
    "regex",
    "delimited_symbol",
    "string_array",
    "symbol_array",
    "bare_string",
    "bare_symbol",
    "parenthesized_statements",
];

/// Conservative side-effect free check (`Node#pure?`).
pub fn pure(source: &SourceFile, node: Node<'_>) -> bool {
    let kind = node.kind();
    if LEAVES.contains(&kind) {
        true
    } else if kind == "identifier" {
        local_var(source, node)
    } else if GROUPS.contains(&kind) {
        statements(node).into_iter().all(|c| pure(source, c))
    } else if kind == "binary" {
        let logical = matches!(binary_op(source, node), Some(b"&&" | b"||" | b"and" | b"or"));
        logical && statements(node).into_iter().all(|c| pure(source, c))
    } else {
        false
    }
}

/// Does the value of `node` matter (`Node#value_used?`)?
pub fn value_used(node: Node<'_>) -> bool {
    match node.parent() {
        Some(parent) if parent.kind() != "program" => parent_uses(parent, node),
        _ => false,
    }
}

fn parent_uses(parent: Node<'_>, node: Node<'_>) -> bool {
    let kind = parent.kind();
    if SEQUENCES.contains(&kind) {
        statements(parent).last().is_some_and(|l| l.id() == node.id()) && value_used(parent)
    } else if CONDITIONALS.contains(&kind) {
        is_field(parent, "condition", node) || value_used(parent)
    } else if LOOPS.contains(&kind) {
        is_field(parent, "condition", node)
    } else {
        other_uses(parent, node)
    }
}

fn other_uses(parent: Node<'_>, node: Node<'_>) -> bool {
    match parent.kind() {
        "case" => is_field(parent, "value", node) || value_used(parent),
        "for" => !is_field(parent, "body", node) || value_used(parent),
        kind => !TRANSPARENT.contains(&kind) || value_used(parent),
    }
}
