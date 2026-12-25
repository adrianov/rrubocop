//! Rails/WhereRange — ranges instead of manual SQL comparisons.
//!
//! Reference: rubocop-rails 2.32.0 Rails/WhereRange.
//! `where('age >= ?', 18)` → `where(age: 18..)`, including `<=`, the
//! `>= ? AND <= ?` spans, and their `:name` forms over `where`/`where.not`.

mod ast;
mod template;

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct WhereRange;

const MSG: &str = "Use `%<good_method>s` instead of manually constructing SQL.";

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

/// `where` receiver name for a plain `where` or a `where.not` call.
fn where_or_not_name(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    match call_method_name(source, node)? {
        b"where" => Some("where"),
        b"not" => {
            let receiver = call_receiver(node)?;
            if !is_call_kind(receiver.kind()) {
                return None;
            }
            (call_method_name(source, receiver) == Some(b"where")).then_some("not")
        }
        _ => None,
    }
}

/// `where(['age >= ?', 18])` — template plus remaining array items.
fn array_template<'a>(source: &SourceFile, array: Node<'a>) -> Option<(Node<'a>, Vec<Node<'a>>)> {
    let items = ast::pair_children_all(array);
    let template = *items.first()?;
    ast::string_content(source, template)?;
    Some((template, items[1..].to_vec()))
}

/// `(template, values)` — a bare string template plus one-or-more values,
/// or the array form `where(['age >= ?', 18])`.
fn where_args<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Vec<Node<'a>>)> {
    let args = argument_nodes(node);
    let first = *args.first()?;
    ast::string_content(source, first)?;
    if first.kind() == "array" {
        array_template(source, first)
    } else {
        (args.len() >= 2).then(|| (first, args[1..].to_vec()))
    }
}

/// The `where.not` flavor spans from the receiver's `where` selector.
fn offense_start(node: Node<'_>, name: &str) -> Option<usize> {
    if name != "not" {
        return Some(method_node(node)?.start_byte());
    }
    let receiver = call_receiver(node)?;
    Some(method_node(receiver)?.start_byte())
}

/// `(start, end, good_method)` for the offense span.
fn correction(
    source: &SourceFile,
    node: Node<'_>,
    name: &str,
    beginless_ok: bool,
) -> Option<(usize, usize, String)> {
    let (template, values) = where_args(source, node)?;
    let text = template::template_text(source, template)?;
    let (column, value) = template::extract(source, text, &values, beginless_ok)?;
    let good = template::good_method(name, &column, &value);
    let start = offense_start(node, name)?;
    Some((start, node.end_byte(), good))
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    if config.get_f64("TargetRailsVersion", 6.0) < 6.0 {
        return None;
    }
    let name = where_or_not_name(source, node)?;
    let beginless_ok = config.get_f64("TargetRubyVersion", 2.7) >= 2.7;
    let (start, end, good) = correction(source, node, name, beginless_ok)?;
    let message = MSG.replace("%<good_method>s", &good);
    Some(Hit::new(start, end, message).edit(start, end, good))
}

impl Cop for WhereRange {
    fn name(&self) -> &'static str {
        "Rails/WhereRange"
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
        &[b"where", b"not"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(self, source, offense(source, node, config), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(WhereRange, "cops/rails/where_range");
}
