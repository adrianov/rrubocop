//! Rails/WhereNot — `where.not(...)` instead of negated SQL strings.
//!
//! Reference: rubocop-rails 2.32.0 Rails/WhereNot.
//! `where('name != ?', 'Gabe')` → `where.not(name: 'Gabe')`, plus the
//! `<>`, `= :name`, `NOT IN`, and `IS NOT NULL` shapes.

mod ast;
mod template;

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, method_node};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct WhereNot;

const MSG: &str =
    "Use `%<good_method>s` instead of manually constructing negated SQL in `where`.";

/// The `.` / `&.` token connecting the receiver to this call's method.
fn call_dot(source: &SourceFile, node: Node<'_>) -> &'static str {
    let mut cur = node.walk();
    let csend = node.children(&mut cur).any(|c| !c.is_named() && crate::cop::shared::node_bytes(source, c) == b"&.");
    if csend {
        "&."
    } else {
        "."
    }
}

/// `(template, optional value)` — a bare string or a leading array pair.
fn where_args<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Option<Node<'a>>)> {
    let args = argument_nodes(node);
    let first = *args.first()?;
    ast::string_content(source, first)?;
    if first.kind() == "array" {
        array_template(source, first)
    } else {
        (args.len() <= 2).then(|| (first, args.get(1).map(|c| *c)))
    }
}

/// `where(['name != ?', value])` — template plus at most one value.
fn array_template<'a>(source: &SourceFile, array: Node<'a>) -> Option<(Node<'a>, Option<Node<'a>>)> {
    let items = ast::pair_children(array);
    let template = *items.first()?;
    ast::string_content(source, template)?;
    (items.len() <= 2).then(|| (template, items.get(1).map(|c| *c)))
}

/// `(start, end, good_method)` for the offense span.
fn correction(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize, String)> {
    let (template, value_node) = where_args(source, node)?;
    let text = template::template_text(source, template)?;
    let (column, value) = template::extract(source, text, value_node)?;
    let good = template::good_method(call_dot(source, node), &column, &value);
    Some((method_node(node)?.start_byte(), node.end_byte(), good))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if call_method_name(source, node) != Some(b"where") {
        return None;
    }
    let (start, end, good) = correction(source, node)?;
    let message = MSG.replace("%<good_method>s", &good);
    Some(Hit::new(start, end, message).edit(start, end, good))
}

impl Cop for WhereNot {
    fn name(&self) -> &'static str {
        "Rails/WhereNot"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"where"]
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
    crate::cop_fixture_tests!(WhereNot, "cops/rails/where_not");
}
