//! Local-variable scope analysis for Lint/UselessNumericOperation.
//!
//! The reference matcher `(call (call nil? $_) $_ (int $_))` only matches
//! bare identifiers the parser treats as method calls. Once a scope binds
//! the name (parameter, assignment, `for` pattern, `rescue => e`), the
//! receiver is an lvar and the matcher never matches.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

/// Scopes that bind lvars: block-like scopes chain outward, the rest are
/// hard stops (`program` binds plain top-level assignments).
const CHAIN_SCOPES: [&str; 3] = ["block", "do_block", "lambda"];
const STOP_SCOPES: [&str; 7] = [
    "method", "defs", "class", "module", "sclass", "singleton_class", "program",
];
const NESTED_SCOPES: [&str; 8] =
    ["block", "do_block", "lambda", "method", "defs", "class", "module", "sclass"];

/// True when `name_node` resolves to a local variable, not a method call.
pub(super) fn is_lvar(source: &SourceFile, name_node: Node<'_>) -> bool {
    let name = node_bytes(source, name_node);
    let mut cur = Some(name_node);
    while let Some(scope) = cur {
        match scope.kind() {
            "for" => {
                if binds_pattern(source, scope, name) {
                    return true;
                }
            }
            k if CHAIN_SCOPES.contains(&k) => {
                if scope_binds(source, scope, name, name_node) {
                    return true;
                }
            }
            k if STOP_SCOPES.contains(&k) => {
                return scope_binds(source, scope, name, name_node);
            }
            _ => {}
        }
        cur = scope.parent();
    }
    false
}

fn scope_binds(source: &SourceFile, scope: Node<'_>, name: &[u8], use_node: Node<'_>) -> bool {
    binds_params(source, scope, name) || binds_assignments(source, scope, name, use_node)
}

fn binds_params(source: &SourceFile, scope: Node<'_>, name: &[u8]) -> bool {
    ["parameters", "parameter"]
        .iter()
        .find_map(|f| scope.child_by_field_name(f))
        .is_some_and(|params| matches_identifier(params, source, name))
}

fn binds_assignments(
    source: &SourceFile,
    scope: Node<'_>,
    name: &[u8],
    use_node: Node<'_>,
) -> bool {
    let mut found = false;
    let mut cur = scope.walk();
    for child in scope.children(&mut cur) {
        collect_binding(source, child, name, use_node, &mut found);
    }
    found
}

/// Walk the scope body, skipping nested scope subtrees.
fn collect_binding(
    source: &SourceFile,
    node: Node<'_>,
    name: &[u8],
    use_node: Node<'_>,
    found: &mut bool,
) {
    if *found || NESTED_SCOPES.contains(&node.kind()) {
        return;
    }
    if binds_directly(source, node, name, use_node) {
        *found = true;
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        collect_binding(source, child, name, use_node, found);
    }
}

/// Lexically-earlier binding of `name`: plain/operator/multiple assignment,
/// `for` pattern, or `rescue => name`, all ahead of `use_node` in the scope.
fn binds_directly(source: &SourceFile, node: Node<'_>, name: &[u8], use_node: Node<'_>) -> bool {
    let before_use = node.end_byte() <= use_node.start_byte();
    match node.kind() {
        "assignment" | "operator_assignment" => node
            .child_by_field_name("left")
            .is_some_and(|left| left.kind() == "identifier" && before_use && node_bytes(source, left) == name),
        "multiple_assignment" | "rescue" => {
            before_use && matches_identifier(node, source, name)
        }
        "for" => before_use && binds_pattern(source, node, name),
        _ => false,
    }
}

fn binds_pattern(source: &SourceFile, for_node: Node<'_>, name: &[u8]) -> bool {
    for_node
        .child_by_field_name("pattern")
        .is_some_and(|pattern| node_bytes(source, pattern) == name)
}

/// Any descendant identifier equal to `name`.
fn matches_identifier(node: Node<'_>, source: &SourceFile, name: &[u8]) -> bool {
    if node.kind() == "identifier" {
        return node_bytes(source, node) == name;
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|child| matches_identifier(child, source, name))
}
