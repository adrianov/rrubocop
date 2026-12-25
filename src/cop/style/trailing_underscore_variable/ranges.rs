//! Mlhs scanning and offense ranges for TrailingUnderscoreVariable.

use tree_sitter::Node;

use super::rhs_start;
use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

/// Left-hand variable shapes scanned by the reference (`lvasgn`, `splat`).
fn disallowed_kind(node: Node<'_>) -> bool {
    matches!(node.kind(), "identifier" | "rest_assignment")
}

fn variable_name<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    match node.kind() {
        "identifier" => Some(node_bytes(source, node)),
        "rest_assignment" => node
            .named_child(0)
            .filter(|c| c.kind() == "identifier")
            .map(|c| node_bytes(source, c)),
        _ => None,
    }
}

fn underscore_variable<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    variable_name(source, node).filter(|name| name.starts_with(b"_"))
}

/// First trailing underscore variable scanning right-to-left; `None` when
/// the scan hits a non-underscore variable (or a named one under the
/// `AllowNamedUnderscoreVariables` default).
fn first_trailing<'a>(
    source: &'a SourceFile,
    variables: &[Node<'a>],
    allow_named: bool,
) -> Option<Node<'a>> {
    let mut found = None;
    for variable in variables.iter().rev() {
        if !disallowed_kind(*variable) {
            break;
        }
        let Some(name) = underscore_variable(source, *variable) else {
            break;
        };
        if allow_named && name != b"_" {
            break;
        }
        found = Some(*variable);
    }
    found
}

/// `_, *rest, _` — a splat before the trailing underscore blocks correction.
fn splat_before(variables: &[Node<'_>], first_offense: Node<'_>) -> bool {
    let index = variables
        .iter()
        .rposition(|v| v.id() == first_offense.id())
        .unwrap_or(0);
    variables[..index]
        .iter()
        .any(|v| v.kind() == "rest_assignment")
}

fn is_underscore_named(source: &SourceFile, node: Node<'_>) -> bool {
    underscore_variable(source, node)
        .map(|n| n == b"_")
        .unwrap_or(false)
}

struct Mlhs<'a> {
    variables: Vec<Node<'a>>,
    span: Node<'a>,
    parenthesized: bool,
}

/// The masgn left side: a sole `(a, _)` destructuring is the parenthesized
/// top-level mlhs; deeper destructurings are nested mlhs nodes.
fn mlhs<'a>(source: &'a SourceFile, left: Node<'a>) -> Mlhs<'a> {
    let mut cur = left.walk();
    let children: Vec<Node<'a>> = left.children(&mut cur).filter(|c| c.is_named()).collect();
    if let [only] = children.as_slice() {
        if only.kind() == "destructured_left_assignment" {
            let mut inner = only.walk();
            let variables: Vec<Node<'a>> =
                only.children(&mut inner).filter(|c| c.is_named()).collect();
            return Mlhs {
                variables,
                span: *only,
                parenthesized: true,
            };
        }
    }
    let _ = source;
    Mlhs {
        variables: children,
        span: left,
        parenthesized: false,
    }
}

/// The `=` operator token of `assignment`, if any.
fn assignment_operator<'a>(source: &'a SourceFile, assignment: Node<'a>) -> Option<Node<'a>> {
    assignment
        .children(&mut assignment.walk())
        .find(|c| !c.is_named() && node_bytes(source, *c) == b"=")
}

/// All-underscore list: the whole left side is unused.
fn all_underscore_range(mlhs: &Mlhs<'_>, assignment: Node<'_>) -> std::ops::Range<usize> {
    mlhs.span.start_byte()..rhs_start(assignment)
}

fn all_underscore_list(source: &SourceFile, mlhs: &Mlhs<'_>, first_offense: Node<'_>) -> bool {
    let first = mlhs.variables.first();
    (first_offense.id() == first.map(|v| v.id()).unwrap_or(0))
        && first.is_some_and(|v| is_underscore_named(source, *v))
        && mlhs
            .variables
            .iter()
            .all(|v| is_underscore_named(source, *v))
}

fn offense_range(
    source: &SourceFile,
    assignment: Node<'_>,
    mlhs: &Mlhs<'_>,
    first_offense: Node<'_>,
) -> Option<std::ops::Range<usize>> {
    if all_underscore_list(source, mlhs, first_offense) {
        return Some(all_underscore_range(mlhs, assignment));
    }
    if mlhs.parenthesized {
        return Some((first_offense.start_byte() - 1)..(mlhs.span.end_byte() - 1));
    }
    let operator = assignment_operator(source, assignment)?;
    Some(first_offense.start_byte()..operator.start_byte())
}

/// Offense ranges for one mlhs: the trailing-underscore removal plus the
/// nested destructurings' own ranges.
pub(super) fn unneeded_ranges(
    source: &SourceFile,
    assignment: Node<'_>,
    left: Node<'_>,
    allow_named: bool,
) -> Vec<std::ops::Range<usize>> {
    let mlhs = mlhs(source, left);
    let mut ranges = Vec::new();
    // Nested destructurings (only when not consumed as the top level).
    if !mlhs.parenthesized {
        for variable in &mlhs.variables {
            if variable.kind() == "destructured_left_assignment" {
                ranges.extend(unneeded_ranges(source, assignment, *variable, allow_named));
            }
        }
    }
    let Some(first_offense) = first_trailing(source, &mlhs.variables, allow_named) else {
        return ranges;
    };
    if splat_before(&mlhs.variables, first_offense) {
        return ranges;
    }
    if let Some(range) = offense_range(source, assignment, &mlhs, first_offense) {
        ranges.push(range);
    }
    ranges
}
