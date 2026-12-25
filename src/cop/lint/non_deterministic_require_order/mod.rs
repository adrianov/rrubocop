//! Lint/NonDeterministicRequireOrder — sort `Dir.glob` before requiring.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/non_deterministic_require_order.rb

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, is_const_named, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/NonDeterministicRequireOrder.
pub struct NonDeterministicRequireOrder;

const MSG: &str = "Sort files before requiring them.";

use self::corrections::{correct_block, correct_block_pass};
use self::require_shapes::{has_numbered_require, require_method_pass, requires_param};

mod corrections;
mod require_shapes;

fn block_parameters(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| c.kind() == "block_parameters")
}

/// Parameter names (`identifier` children of `block_parameters`).
fn param_names(source: &SourceFile, node: Node<'_>) -> Vec<Vec<u8>> {
    let Some(params) = block_parameters(node) else {
        return Vec::new();
    };
    let mut cur = params.walk();
    params
        .named_children(&mut cur)
        .filter(|c| c.kind() == "identifier")
        .map(|c| node_bytes(source, c).to_vec())
        .collect()
}

/// Body statements of a block: named children except the parameters node,
/// with `block_body` wrappers unwrapped (`{ }` blocks) and `do…end` body
/// statement siblings kept individually.
fn body_statements(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    let mut out = Vec::new();
    for child in node.children(&mut cur).collect::<Vec<_>>() {
        if !child.is_named() || child.kind() == "block_parameters" {
            continue;
        }
        if child.kind() == "block_body" {
            let mut inner = child.walk();
            out.extend(child.children(&mut inner).collect::<Vec<_>>());
        } else {
            out.push(child);
        }
    }
    out
}

/// `Dir[x]` (element_reference on `Dir`) or `Dir.glob(x)` / `Dir[x]` call.
fn dir_index_call(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "element_reference" => node
            .child_by_field_name("object")
            .is_some_and(|o| is_const_named(source, o, b"Dir")),
        "call" | "command" | "command_call" => {
            call_receiver(node).is_some_and(|r| is_const_named(source, r, b"Dir"))
                && matches!(call_method_name(source, node), Some(b"glob" | b"[]"))
        }
        _ => false,
    }
}

/// `Dir.glob(x)` with the loop block attached to the glob call itself.
fn glob_call(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command" | "command_call")
        && call_receiver(node).is_some_and(|r| is_const_named(source, r, b"Dir"))
        && call_method_name(source, node) == Some(b"glob".as_slice())
}

/// `Dir.glob(x) { }` (true) or `Dir[x].each { }` / `Dir.glob(x).each { }` (false).
fn unsorted_dir_loop(source: &SourceFile, send_node: Node<'_>) -> Option<bool> {
    let meth = call_method_name(source, send_node)?;
    if meth == b"each" {
        let receiver = call_receiver(send_node)?;
        dir_index_call(source, receiver).then_some(false)
    } else if meth == b"glob" {
        Some(glob_call(source, send_node))
    } else {
        None
    }
}

/// `&method(:require)` / `&method(:require_relative)` block argument.
/// `Dir[x].each` → `Dir[x].sort.each`; glob-direct keeps the full call text.

fn report(
    cop: &NonDeterministicRequireOrder,
    source: &SourceFile,
    anchor: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(anchor.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, MSG.to_string()));
}

impl Cop for NonDeterministicRequireOrder {
    fn name(&self) -> &'static str {
        "Lint/NonDeterministicRequireOrder"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false // Safe: false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block", "block_argument"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        // maximum_target_ruby_version 2.7
        if config.get_f64("TargetRubyVersion", 2.7) > 2.7 {
            return;
        }
        if node.kind() == "block_argument" {
            check_block_pass(self, source, node, diagnostics, corrections);
        } else {
            check_block(self, source, node, diagnostics, corrections);
        }
    }
}

fn check_block(
    cop: &NonDeterministicRequireOrder,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let Some(send_node) = node.parent() else {
        return;
    };
    let Some(glob_direct) = unsorted_dir_loop(source, send_node) else {
        return;
    };
    let statements = body_statements(node);
    // `(args (arg $_))`: exactly one named parameter; blocks without a
    // parameters node are Ruby 3 numbered-parameter blocks (`{ require _1 }`).
    let matches_body = if block_parameters(node).is_some() {
        let names = param_names(source, node);
        names.len() == 1 && requires_param(source, &statements, &names[0])
    } else {
        has_numbered_require(source, &statements)
    };
    if !matches_body {
        return;
    }
    report(cop, source, send_node, diagnostics);
    correct_block(cop.name(), source, send_node, node, glob_direct, corrections);
}

fn check_block_pass(
    cop: &NonDeterministicRequireOrder,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    if !require_method_pass(source, node) {
        return;
    }
    let Some((parent, glob_direct)) = pass_target(source, node) else {
        return;
    };
    report(cop, source, parent, diagnostics);
    correct_block_pass(cop.name(), source, parent, node, glob_direct, corrections);
}

/// Owning call of a block argument plus whether it is a direct `Dir.glob`.
fn pass_target<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, bool)> {
    let parent = pass_owner(node)?;
    let meth = call_method_name(source, parent)?;
    let glob_direct = if meth == b"glob" {
        glob_call(source, parent).then_some(true)?
    } else if meth == b"each" {
        each_over_dir_index(source, parent)?
    } else {
        return None;
    };
    Some((parent, glob_direct))
}

/// ts-ruby nests the block argument inside `argument_list`; the owning
/// call is the argument list's parent.
fn pass_owner(node: Node<'_>) -> Option<Node<'_>> {
    node.parent()
        .filter(|p| p.kind() != "argument_list")
        .or_else(|| node.parent().and_then(|p| p.parent()))
        .filter(|p| matches!(p.kind(), "call" | "command" | "command_call"))
}

/// `each` over an unsorted `Dir[]`/`Dir.glob` receiver.
fn each_over_dir_index(source: &SourceFile, parent: Node<'_>) -> Option<bool> {
    let receiver = call_receiver(parent)?;
    dir_index_call(source, receiver).then_some(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        NonDeterministicRequireOrder,
        "cops/lint/non_deterministic_require_order"
    );
}

