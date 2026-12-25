//! Constant-path naming and RuboCop `fully_qualified_constant_name` keying
//! for Lint/ConstantReassignment.

use tree_sitter::Node;

use crate::parse::source::SourceFile;

pub(super) fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

/// Short (final) name of a `constant` / `scope_resolution` left side.
pub(super) fn short_name(source: &SourceFile, node: Node<'_>) -> String {
    let name = node.child_by_field_name("name").unwrap_or(node);
    text(source, name)
}

fn string_content_text(source: &SourceFile, node: Node<'_>) -> String {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() == "string_content")
        .map(|c| text(source, c))
        .collect()
}

/// Argument of a `remove_const` call as a plain name.
pub(super) fn removed_constant(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let args = node.child_by_field_name("arguments")?;
    let mut cur = args.walk();
    let arg = args
        .named_children(&mut cur)
        .find(|c| matches!(c.kind(), "simple_symbol" | "delimited_symbol" | "string"))?;
    match arg.kind() {
        "simple_symbol" => Some(text(source, arg).trim_start_matches(':').to_string()),
        "delimited_symbol" | "string" => Some(string_content_text(source, arg)),
        _ => None,
    }
}

/// Left side of an assignment is a constant (plain or scoped path).
pub(super) fn is_const_branch(node: Node<'_>) -> bool {
    matches!(node.kind(), "constant" | "scope_resolution")
}

pub(super) fn starts_absolute(source: &SourceFile, node: Node<'_>) -> bool {
    source.as_bytes()[node.start_byte()..].starts_with(b"::")
}

/// Enclosing class/module short names, outermost first.
pub(super) fn ancestor_namespaces(source: &SourceFile, node: Node<'_>) -> Vec<String> {
    let mut names = Vec::new();
    let mut cur = node.parent();
    while let Some(p) = cur {
        if matches!(p.kind(), "class" | "module") {
            if let Some(name) = p.child_by_field_name("name") {
                names.push(short_name(source, name));
            }
        }
        cur = p.parent();
    }
    names.reverse();
    names
}

/// All const short names of the path, outermost first (final included).
/// `self::X` stops at the `self` segment (not a const name).
fn const_path_names(source: &SourceFile, left: Node<'_>) -> Vec<String> {
    let mut names_rev = Vec::new();
    let mut cur = Some(left);
    while let Some(n) = cur {
        match n.kind() {
            "constant" => {
                names_rev.push(text(source, n));
                break;
            }
            "scope_resolution" => {
                names_rev.push(short_name(source, n));
                cur = n.child_by_field_name("scope");
            }
            _ => break,
        }
    }
    names_rev.reverse();
    names_rev
}

/// RuboCop's `fully_qualified_constant_name`:
/// - absolute (`::A::X`): const names joined, cbase dropped (`A::X`);
///   bare `::X` keeps a `::` prefix;
/// - otherwise: `::` + enclosing namespaces + path segments + name.
pub(super) fn fully_qualified_key(
    source: &SourceFile,
    left: Node<'_>,
    ancestors: &[String],
    final_name: &str,
) -> String {
    let names = const_path_names(source, left);
    if starts_absolute(source, left) {
        return if names.len() <= 1 {
            format!("::{final_name}")
        } else {
            names.join("::")
        };
    }
    let mut parts: Vec<&str> = ancestors.iter().map(|s| s.as_str()).collect();
    parts.extend(names.iter().map(|s| s.as_str()));
    format!("::{}", parts.join("::"))
}

/// Key under which a `remove_const` call removes the assignment
/// (namespace-relative, like the offense side).
pub(super) fn removed_key(ancestors: &[String], constant: &str) -> String {
    format!("::{}::{}", ancestors.join("::"), constant)
}
