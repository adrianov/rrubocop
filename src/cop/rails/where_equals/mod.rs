//! Rails/WhereEquals — hash conditions instead of SQL strings in `where`.
//!
//! Reference: rubocop-rails 2.32.0 Rails/WhereEquals.
//! `where('name = ?', 'Gabe')` → `where(name: 'Gabe')`, plus the `= :name`,
//! `IN (?)`, and `IS NULL` shapes over `where` and `where.not`.

mod ast;
mod template;

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct WhereEquals;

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

/// `(template, optional value)` — a bare string or a leading array pair.
fn where_args<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Option<Node<'a>>)> {
    let args = crate::cop::shared::argument_nodes(node);
    let first = *args.first()?;
    ast::string_content(source, first)?;
    if first.kind() == "array" {
        array_template(source, first)
    } else {
        (args.len() <= 2).then(|| (first, args.get(1).map(|c| *c)))
    }
}

/// `where(['name = ?', value])` — template plus at most one value.
fn array_template<'a>(source: &SourceFile, array: Node<'a>) -> Option<(Node<'a>, Option<Node<'a>>)> {
    let items = ast::pair_children(array);
    let template = *items.first()?;
    ast::string_content(source, template)?;
    (items.len() <= 2).then(|| (template, items.get(1).map(|c| *c)))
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
fn correction(source: &SourceFile, node: Node<'_>, name: &str) -> Option<(usize, usize, String)> {
    let (template, value_node) = where_args(source, node)?;
    let text = template::template_text(source, template)?;
    let (column, value) = template::extract(source, text, value_node)?;
    let start = offense_start(node, name)?;
    Some((start, node.end_byte(), template::good_method(name, &column, &value)))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let name = where_or_not_name(source, node)?;
    let (start, end, good) = correction(source, node, name)?;
    let message = MSG.replace("%<good_method>s", &good);
    Some(Hit::new(start, end, message).edit(start, end, good))
}

impl Cop for WhereEquals {
    fn name(&self) -> &'static str {
        "Rails/WhereEquals"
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
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(self, source, offense(source, node), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(WhereEquals, "cops/rails/where_equals");
}
