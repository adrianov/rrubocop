//! Rails/ThreeStateBooleanColumn — boolean columns need default + NOT NULL.
//!
//! Reference: rubocop-rails 2.32.0 Rails/ThreeStateBooleanColumn.
//! `add_column :users, :active, :boolean` → require
//! `default: true, null: false` (or equivalent `change_column_null`).

mod options;

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ThreeStateBooleanColumn;

const MSG: &str = "Boolean columns should always have a default value and a `NOT NULL` constraint.";

/// `(send nil? :add_column _ <boolean> options?)`.
fn match_add_column<'a>(
    source: &SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Option<Node<'a>>)> {
    if call_receiver(node).is_some() {
        return None;
    }
    let args = argument_nodes(node);
    (args.len() >= 3 && options::is_boolean_type(source, args[2]))
        .then(|| (args[1], args.get(3).map(|n| *n)))
}

/// `(send !nil? :column <boolean> options?)`.
fn match_column<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Option<Node<'a>>)> {
    call_receiver(node)?;
    let args = argument_nodes(node);
    (args.len() >= 2 && options::is_boolean_type(source, args[1]))
        .then(|| (args[0], args.get(2).map(|n| *n)))
}

/// `(send !nil? :boolean options?)`.
fn match_boolean<'a>(_source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Option<Node<'a>>)> {
    call_receiver(node)?;
    let args = argument_nodes(node);
    (!args.is_empty()).then(|| (args[0], args.get(1).map(|n| *n)))
}

/// `(column, options)` per the reference patterns.
fn match_shape<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Option<Node<'a>>)> {
    match call_method_name(source, node)? {
        b"add_column" => match_add_column(source, node),
        b"column" => match_column(source, node),
        b"boolean" => match_boolean(source, node),
        _ => None,
    }
}

/// `create_table` / `change_table` ancestor block's table argument.
fn table_node_of_block<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node;
    while let Some(parent) = cur.parent() {
        if matches!(parent.kind(), "block" | "do_block") {
            let call = parent.parent()?;
            let name = call_method_name(source, call)?;
            if name == b"create_table" || name == b"change_table" {
                return argument_nodes(call).first().map(|n| *n);
            }
        }
        cur = parent;
    }
    None
}

fn table_node<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node) == Some(b"add_column") {
        argument_nodes(node).first().map(|n| *n)
    } else {
        table_node_of_block(source, node)
    }
}

/// Nearest enclosing method definition, if any.
fn nearest_def(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node;
    while let Some(parent) = cur.parent() {
        if options::is_def_kind(parent.kind()) {
            return Some(parent);
        }
        cur = parent;
    }
    None
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let (column_node, options) = match_shape(source, node)?;
    if options::required(source, options) {
        return None;
    }
    if let Some(def_node) = nearest_def(node) {
        // Inside a def: only report when the table is known and not
        // accompanied by `change_column_null`.
        let table = table_node(source, node)?;
        if options::has_change_column_null(source, def_node, table, column_node) {
            return None;
        }
    }
    Some(Hit::node(node, MSG.to_string()))
}

impl Cop for ThreeStateBooleanColumn {
    fn name(&self) -> &'static str {
        "Rails/ThreeStateBooleanColumn"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"add_column", b"column", b"boolean"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        ThreeStateBooleanColumn,
        "cops/rails/three_state_boolean_column"
    );
}
