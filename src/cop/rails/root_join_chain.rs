//! Rails/RootJoinChain — use a single `#join` instead of chaining on
//! `Rails.root` / `Rails.public_path`.
//!
//! Reference: rubocop-rails 2.32.0 Rails/RootJoinChain.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, is_const_named, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RootJoinChain;

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

fn method_is(source: &SourceFile, node: Node<'_>, names: &[&[u8]]) -> bool {
    call_method_name(source, node)
        .is_some_and(|m| names.iter().any(|n| m == *n))
}

/// `(send (const {nil? cbase} :Rails) {:root :public_path})`
fn rails_root(source: &SourceFile, node: Node<'_>) -> bool {
    is_call_kind(node.kind())
        && method_is(source, node, &[b"root", b"public_path"])
        && call_receiver(node)
            .is_some_and(|r| is_const_named(source, r, b"Rails"))
}

/// True when `node` is itself an argument of an outer `join` (chain tail).
fn inside_outer_join(source: &SourceFile, node: Node<'_>) -> bool {
    node.parent()
        .filter(|p| is_call_kind(p.kind()) && call_method_name(source, *p) == Some(b"join"))
        .is_some()
}

/// `join` chain arguments collected up to the `Rails.root` receiver.
fn join_chain_args<'a>(
    source: &'a SourceFile,
    recv: Node<'a>,
    node: Node<'a>,
) -> Option<(Node<'a>, Vec<Node<'a>>)> {
    let mut args: Vec<Node<'_>> = argument_nodes(node);
    let mut cur = recv;
    while is_call_kind(cur.kind()) && call_method_name(source, cur) == Some(b"join") {
        let mut inner = argument_nodes(cur);
        inner.extend(args);
        args = inner;
        cur = call_receiver(cur)?;
    }
    if !rails_root(source, cur) {
        return None;
    }
    Some((cur, args))
}

/// Comma-joined argument text of the flattened join.
fn join_args_text(source: &SourceFile, args: &[Node<'_>]) -> String {
    args.iter()
        .map(|a| node_text(source, *a))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Flattened `.join(...)` hit starting after the root receiver's method.
fn join_hit(source: &SourceFile, node: Node<'_>, cur: Node<'_>, args: &[Node<'_>]) -> Hit {
    // Replace `.join(a).join(b)` with `.join(a, b)` starting after `root`.
    let start = cur
        .child_by_field_name("method")
        .map(|m| m.end_byte())
        .unwrap_or(cur.end_byte());
    let end = node.end_byte();
    let replacement = format!(".join({})", join_args_text(source, args));
    let root_source = node_text(source, cur);
    let msg = format!("Use `{root_source}.join(...)` instead of chaining `#join` calls.");
    let mut hit = Hit::new(node.start_byte(), end, msg);
    hit.edits.push((start, end, replacement));
    hit
}

fn check_call(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    // Only report at the end of the chain.
    if inside_outer_join(source, node) {
        return;
    }
    // A single `Rails.root.join(...)` is fine.
    let Some(recv) = call_receiver(node) else {
        return;
    };
    if rails_root(source, recv) {
        return;
    }
    // Collect arguments up to the `Rails.root` receiver.
    let Some((cur, args)) = join_chain_args(source, recv, node) else {
        return;
    };
    let hit = join_hit(source, node, cur, &args);
    emit_opt(cop, source, Some(hit), diagnostics, corrections);
}

impl Cop for RootJoinChain {
    fn name(&self) -> &'static str {
        "Rails/RootJoinChain"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"join"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_call(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RootJoinChain, "cops/rails/root_join_chain");
}
