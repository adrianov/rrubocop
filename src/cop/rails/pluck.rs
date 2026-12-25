//! Rails/Pluck — prefer `pluck` over `map { |x| x[:key] }` / `map(&:key)`.
//!
//! Reference: rubocop-rails 2.32.0 Rails/Pluck.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_safe_navigation, for_each_descendant, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct Pluck;

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

/// RuboCop: `return if node.each_ancestor(:any_block).any?` — outer block wins.
fn has_block_ancestor(node: Node<'_>) -> bool {
    let mut p = node.parent();
    while let Some(cur) = p {
        if cur.kind() == "block" || cur.kind() == "do_block" {
            return true;
        }
        p = cur.parent();
    }
    false
}

fn block_statements<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let Some(body) = node.child_by_field_name("body") else {
        return Vec::new();
    };
    let mut cur = body.walk();
    body.named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .collect()
}

/// Sole block parameter name (`|u|`), if the block has exactly one.
fn explicit_block_argument<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<String> {
    let params = node.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    let named: Vec<Node<'_>> = params.named_children(&mut cur).collect();
    if named.len() != 1 {
        return None;
    }
    Some(node_text(source, named[0]))
}

/// Element-reference argument: the `key` between `[` and `]`.
fn reference_key<'a>(_source: &'a SourceFile, expr: Node<'a>, object: Node<'_>) -> Option<Node<'a>> {
    let mut cur = expr.walk();
    expr.children(&mut cur)
        .find(|c| c.is_named() && c.id() != object.id())
}

/// RuboCop `use_block_argument_in_key?`: the key must not mention the block argument.
fn key_references_block_argument(source: &SourceFile, key: Node<'_>, name: &str) -> bool {
    let name = name.as_bytes();
    let mut found = false;
    for_each_descendant(key, |d| {
        if d.kind() == "identifier" && node_bytes(source, d) == name {
            found = true;
        }
    });
    found || node_bytes(source, key) == name
}

fn offense(
    source: &SourceFile,
    call: Node<'_>,
    block: Node<'_>,
    key: Node<'_>,
) -> Option<Hit> {
    let method = call.child_by_field_name("method")?;
    let start = method.start_byte();
    let end = block.end_byte();
    let replacement = format!("pluck({})", node_text(source, key));
    let current = String::from_utf8_lossy(&source.as_bytes()[start..end]);
    let msg = format!("Prefer `{replacement}` over `{current}`.");
    Some(Hit::new(start, end, msg).edit(start, end, replacement))
}

/// Parent call of a top-level `map`/`collect` block, not safe-navigated.
fn pluckable_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, &'a [u8])> {
    if has_block_ancestor(node) {
        return None;
    }
    let call = node.parent().filter(|p| is_call_kind(p.kind()))?;
    if call_safe_navigation(call) {
        return None;
    }
    let meth = call_method_name(source, call)?;
    matches!(meth, b"map" | b"collect").then_some((call, meth))
}

/// Sole `obj[key]` statement of the block; returns (key, referenced object).
fn block_element_ref_key<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let stmts = block_statements(node);
    if stmts.len() != 1 || stmts[0].kind() != "element_reference" {
        return None;
    }
    let expr = stmts[0];
    let object = expr.child_by_field_name("object")?;
    if object.kind() != "identifier" {
        return None;
    }
    let key = reference_key(source, expr, object)?;
    (key.kind() != "regex").then_some((key, object))
}

/// `use_one_block_argument?`: explicit single param, or implicit `_1`/`it`.
fn block_argument_name<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    object: Node<'_>,
) -> Option<String> {
    match explicit_block_argument(source, node) {
        Some(name) => Some(name),
        None => {
            let name = node_text(source, object);
            (name == "_1" || name == "it").then(|| name.to_string())
        }
    }
}

fn check_block(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some((call, _)) = pluckable_call(source, node) else {
        return;
    };
    let Some((key, object)) = block_element_ref_key(source, node) else {
        return;
    };
    let Some(block_argument) = block_argument_name(source, node, object) else {
        return;
    };
    if key_references_block_argument(source, key, &block_argument) {
        return;
    }
    emit_opt(
        cop,
        source,
        offense(source, call, node, key),
        diagnostics,
        corrections,
    );
}

impl Cop for Pluck {
    fn name(&self) -> &'static str {
        "Rails/Pluck"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_block(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Pluck, "cops/rails/pluck");
}
