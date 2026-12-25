//! Rails/WhereExists — consistent `exists?` style.
//!
//! Reference: rubocop-rails 2.32.0 Rails/WhereExists.
//! EnforcedStyle `exists` (default) prefers `exists?(...)` over
//! `where(...).exists?`; `where` prefers the opposite.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct WhereExists;

const MSG: &str = "Prefer `%<good_method>s` over `%<bad_method>s`.";

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

/// `args.size > 1 || args[0].hash_type? || args[0].array_type?`
/// (trailing kwargs count as a hash argument).
fn convertable_args(args: &[Node<'_>]) -> bool {
    if args.is_empty() {
        return false;
    }
    args.len() > 1
        || matches!(args[0].kind(), "hash" | "array" | "pair")
}

fn args_source(source: &SourceFile, args: &[Node<'_>]) -> String {
    args.iter()
        .map(|a| String::from_utf8_lossy(node_bytes(source, *a)).into_owned())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The `.` / `&.` connecting a receiver to the call.
fn call_dot(source: &SourceFile, node: Node<'_>) -> &'static str {
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if !child.is_named() && node_bytes(source, child) == b"&." {
            return "&.";
        }
    }
    "."
}

/// exists-style: `User.where(...).exists?` — receiver is a `where` call.
fn where_exists_call<'a>(source: &SourceFile, node: Node<'a>) -> Option<Vec<Node<'a>>> {
    // Reference pattern `(call (call _ :where $...) :exists?)`: the `exists?`
    // call is argument-less — `where(...).exists?(x)` is not folded.
    if !argument_nodes(node).is_empty() {
        return None;
    }
    let receiver = call_receiver(node)?;
    if !is_call_kind(receiver.kind()) || call_method_name(source, receiver) != Some(b"where") {
        return None;
    }
    Some(argument_nodes(receiver))
}

/// exists-style highlight: `where(...)` selector through `exists?` selector.
fn correction_range_exists(receiver: Node<'_>, node: Node<'_>) -> (usize, usize) {
    let start = method_node(receiver).map(|m| m.start_byte()).unwrap_or(receiver.start_byte());
    let end = method_node(node).map(|m| m.end_byte()).unwrap_or(node.end_byte());
    (start, end)
}

fn good_method_exists(args: &[Node<'_>], source: &SourceFile) -> String {
    if args.len() > 1 {
        format!("exists?([{}])", args_source(source, args))
    } else {
        format!("exists?({})", args_source(source, &args[..1]))
    }
}

fn good_method_where(args: &[Node<'_>], source: &SourceFile, dot: &str) -> String {
    format!("where({}){dot}exists?", args_source(source, args))
}

fn exists_style_hit(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize, String)> {
    let args = where_exists_call(source, node)?;
    if !convertable_args(&args) {
        return None;
    }
    let receiver = call_receiver(node)?;
    let (start, end) = correction_range_exists(receiver, node);
    Some((start, end, good_method_exists(&args, source)))
}

fn where_style_hit(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize, String)> {
    let args = argument_nodes(node);
    if !convertable_args(&args) {
        return None;
    }
    let method = method_node(node)?;
    let good = good_method_where(&args, source, call_dot(source, node));
    Some((method.start_byte(), node.end_byte(), good))
}

fn offense(source: &SourceFile, node: Node<'_>, style: &str) -> Option<Hit> {
    if call_method_name(source, node) != Some(b"exists?") {
        return None;
    }
    let (start, end, good) = match style {
        "exists" => exists_style_hit(source, node)?,
        "where" => where_style_hit(source, node)?,
        _ => return None,
    };
    let bad = String::from_utf8_lossy(&source.as_bytes()[start..end]).into_owned();
    let message = MSG.replace("%<good_method>s", &good).replace("%<bad_method>s", &bad);
    Some(Hit::new(start, end, message).edit(start, end, good))
}

impl Cop for WhereExists {
    fn name(&self) -> &'static str {
        "Rails/WhereExists"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"exists?"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let style = config.get_str("EnforcedStyle", "exists");
        emit_opt(self, source, offense(source, node, style), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(WhereExists, "cops/rails/where_exists");

    fn where_style() -> CopConfig {
        let mut config = CopConfig::default();
        config.options.insert("EnforcedStyle".into(), serde_yml::Value::String("where".into()));
        config
    }

    #[test]
    fn where_style_flags_exists_with_hash_args() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &WhereExists,
            b"User.exists?(name: 'john')\n     ^^^^^^^^^^^^^^^^^^^^^ Rails/WhereExists: Prefer `where(name: 'john').exists?` over `exists?(name: 'john')`.\nUser.where(name: 'john').exists?\n",
            where_style(),
        );
    }

    #[test]
    fn where_style_clean_when_already_where() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &WhereExists,
            b"User.where(name: 'john').exists?\nuser.posts.where(published: true).exists?\nUser.exists?(1)\n",
            where_style(),
        );
    }
}
