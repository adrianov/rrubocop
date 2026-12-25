//! Rails/WhereMissing — `where.missing(...)` for missing relationships.
//!
//! Reference: rubocop-rails 2.32.0 Rails/WhereMissing.
//! `Post.left_joins(:author).where(authors: { id: nil })` →
//! `Post.where.missing(:author)`. Rails 6.1+ only.

mod removal;
mod search;

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, method_node};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct WhereMissing;

fn joins_association<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let name = call_method_name(source, node)?;
    if name != b"left_joins" && name != b"left_outer_joins" {
        return None;
    }
    search::symbol_value(source, *argument_nodes(node).first()?)
}

/// The matching `where(<assoc>: { id: nil })` inside the same receiver chain.
fn matched_where_node<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    association: &[u8],
) -> Option<(Node<'a>, Node<'a>)> {
    let (where_node, key_pair) = search::in_receiver_chain(source, node)?;
    search::relationship_matches(source, key_pair, association).then_some((where_node, key_pair))
}

fn offense_message(name: &[u8], association: &[u8], where_key: &[u8]) -> String {
    format!(
        "Use `where.missing(:{})` instead of `{}(:{}).where({}: {{ id: nil }})`.",
        String::from_utf8_lossy(association),
        String::from_utf8_lossy(name),
        String::from_utf8_lossy(association),
        String::from_utf8_lossy(where_key),
    )
}

fn offense_hit(
    source: &SourceFile,
    node: Node<'_>,
    where_node: Node<'_>,
    association: &[u8],
    key_pair: Node<'_>,
) -> Option<Hit> {
    let name = call_method_name(source, node).unwrap_or(b"left_joins");
    let where_key = search::key_pair_name(source, key_pair);
    let method = method_node(node)?;
    let start = method.start_byte();
    let end = node.end_byte();
    let mut hit = Hit::new(start, end, offense_message(name, association, where_key))
        .edit(start, method.end_byte(), "where.missing");
    for (s, e) in removal::edits(source, node, where_node) {
        hit = hit.edit(s, e, "");
    }
    Some(hit)
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    if config.get_f64("TargetRailsVersion", 6.1) < 6.1 {
        return None;
    }
    let association = joins_association(source, node)?;
    let (where_node, key_pair) = matched_where_node(source, node, association)?;
    offense_hit(source, node, where_node, association, key_pair)
}

impl Cop for WhereMissing {
    fn name(&self) -> &'static str {
        "Rails/WhereMissing"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"left_joins", b"left_outer_joins"]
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
