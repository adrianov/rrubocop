//! Shared predicates and style checks for Style/AccessModifierDeclarations.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::style::access_modifier_declarations::AccessModifierDeclarations;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

const ATTR_METHODS: &[&[u8]] = &[b"attr", b"attr_reader", b"attr_writer", b"attr_accessor"];
const MODIFIERS: &[&[u8]] = &[b"private", b"protected", b"public", b"module_function"];

/// An `identifier` counts as a bare modifier only at statement level.
pub(crate) fn statement_position(node: Node<'_>) -> bool {
    matches!(
        node.parent().map(|p| p.kind()),
        Some(
            "body_statement"
                | "program"
                | "begin"
                | "else"
                | "ensure"
                | "do"
                | "rescue"
                | "if_modifier"
                | "unless_modifier"
                | "while_modifier"
                | "until_modifier"
        )
    )
}

/// Method-name bytes for calls and for bare `identifier` modifiers.
pub(crate) fn modifier_name<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    match node.kind() {
        "identifier" => Some(node_bytes(source, node)),
        _ => call_method_name(source, node),
    }
}

pub(crate) fn is_modifier_sibling(source: &SourceFile, node: Node<'_>, mods: &[&[u8]]) -> bool {
    matches!(
        modifier_name(source, node),
        Some(n) if mods.contains(&n)
    ) && call_receiver(node).is_none()
}

pub(crate) fn in_excluded_parent(node: Node<'_>) -> bool {
    matches!(
        node.parent().map(|p| p.kind()),
        Some("pair") | Some("block") | Some("do_block")
    )
}

pub(crate) fn allowed_by_flags(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    let args = argument_nodes(node);
    if args.is_empty() {
        return false;
    }
    allowed_arg(source, &args, config)
}

/// Allowed argument shapes: symbols, splat, attr call, or alias_method call.
fn allowed_arg(source: &SourceFile, args: &[Node<'_>], config: &CopConfig) -> bool {
    if config.get_bool("AllowModifiersOnSymbols", true) && symbol_args(args) {
        return true;
    }
    if config.get_bool("AllowModifiersOnAttrs", true)
        && single_call_arg(source, args, ATTR_METHODS)
    {
        return true;
    }
    config.get_bool("AllowModifiersOnAliasMethod", true)
        && single_call_arg(source, args, &[b"alias_method"])
}

/// All `sym` arguments, or a single splat (`*%i[...]`, *CONST, *call).
fn symbol_args(args: &[Node<'_>]) -> bool {
    args.iter().all(|a| a.kind() == "simple_symbol")
        || (args.len() == 1 && args[0].kind() == "splat_argument")
}

fn single_call_arg(source: &SourceFile, args: &[Node<'_>], names: &[&[u8]]) -> bool {
    args.len() == 1
        && args[0].kind() == "call"
        && call_receiver(args[0]).is_none()
        && matches!(
            call_method_name(source, args[0]),
            Some(n) if names.contains(&n)
        )
}

/// Named children of the enclosing statement body (siblings only).
fn modifier_siblings<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let Some(parent) = node.parent() else {
        return Vec::new();
    };
    let mut cur = parent.walk();
    parent
        .children(&mut cur)
        .filter(|c| c.is_named() && c.id() != node.id())
        .collect()
}

/// Group style: report inline modifiers, except the last of a consecutive run
/// of identical inline modifiers (the autocorrect anchor).
pub(crate) fn check_group_style(
    cop: &AccessModifierDeclarations,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    modifier: String,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if argument_nodes(node).is_empty() || parent_is_if(node) {
        return;
    }
    if later_same_inline_modifier(source, node, config) {
        return;
    }
    report(cop, source, node, format!("`{modifier}` should not be inlined in method definitions."), diagnostics);
}

/// True when another identical inline modifier with a method argument comes
/// later, making this one the redundant non-anchor.
fn later_same_inline_modifier(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> bool {
    let Some(name) = call_method_name(source, node) else {
        return false;
    };
    let siblings = modifier_siblings(node);
    siblings
        .iter()
        .skip_while(|s| s.start_byte() < node.start_byte())
        .any(|s| later_inline_candidate(source, *s, name, config))
}

fn later_inline_candidate(
    source: &SourceFile,
    s: Node<'_>,
    name: &[u8],
    config: &CopConfig,
) -> bool {
    matches!(s.kind(), "call" | "command")
        && modifier_name(source, s) == Some(name)
        && !argument_nodes(s).is_empty()
        && !in_excluded_parent(s)
        && !allowed_by_flags(source, s, config)
        && !parent_is_if(s)
        && has_def_argument(s)
}

fn has_def_argument(node: Node<'_>) -> bool {
    argument_nodes(node)
        .first()
        .is_some_and(|a| a.kind() == "method")
}

fn parent_is_if(node: Node<'_>) -> bool {
    matches!(
        node.parent().map(|p| p.kind()),
        Some("if") | Some("if_modifier") | Some("unless_modifier")
    )
}

/// Inline style: report bare modifiers that apply to following `def`s.
pub(crate) fn check_inline_style(
    cop: &AccessModifierDeclarations,
    source: &SourceFile,
    node: Node<'_>,
    modifier: String,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if !argument_nodes(node).is_empty() || grouped_def_count(source, node) == 0 {
        return;
    }
    report(
        cop,
        source,
        node,
        format!("`{modifier}` should be inlined in method definitions."),
        diagnostics,
    );
}

/// Number of `def`s this bare modifier covers before the next bare modifier.
fn grouped_def_count(source: &SourceFile, node: Node<'_>) -> usize {
    let siblings = modifier_siblings(node);
    let mut count = 0usize;
    for s in siblings.iter().skip_while(|s| s.start_byte() < node.start_byte()) {
        if is_modifier_sibling(source, *s, MODIFIERS) && argument_nodes(*s).is_empty() {
            break;
        }
        if s.kind() == "method" {
            count += 1;
        }
    }
    count
}

pub(crate) fn report(
    cop: &AccessModifierDeclarations,
    source: &SourceFile,
    node: Node<'_>,
    message: String,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let method = node.child_by_field_name("method").unwrap_or(node);
    let (line, col) = source.offset_to_line_col(method.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, message));
}
