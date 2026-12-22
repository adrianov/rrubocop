//! FactoryBot/FactoryAssociationWithStrategy — do not hard-code create/build in factories.

use tree_sitter::Node;

use super::support::SPEC_INCLUDE;
use crate::cop::rspec::helpers::{block_body, call_block, group_stmts};
use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct FactoryAssociationWithStrategy;

const MSG: &str = "Use an implicit, explicit or inline definition instead of hard coding a strategy for setting association within factory.";
const HARDCODED: &[&[u8]] = &[b"create", b"build", b"build_stubbed"];

fn factory_or_trait(source: &SourceFile, block: Node<'_>) -> bool {
    block.parent().is_some_and(|call| {
        call_receiver(call).is_none()
            && matches!(call_method_name(source, call), Some(b"factory" | b"trait"))
    })
}

fn empty_args_block(block: Node<'_>) -> bool {
    block.child_by_field_name("parameters").is_none()
}

fn hardcoded_stmt<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    (matches!(node.kind(), "call" | "command")
        && call_receiver(node).is_none()
        && call_method_name(source, node).is_some_and(|m| HARDCODED.iter().any(|&h| h == m)))
    .then_some(node)
}

fn collect_transient<'a>(source: &SourceFile, node: Node<'a>, out: &mut Vec<Node<'a>>) {
    if matches!(node.kind(), "do_block" | "block")
        && node
            .parent()
            .is_some_and(|p| call_method_name(source, p) == Some(b"transient"))
    {
        if let Some(tbody) = block_body(node) {
            for tstmt in group_stmts(tbody) {
                if let Some(block) = call_block(tstmt) {
                    hardcoded_in_attr(source, block, out);
                }
            }
        }
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        collect_transient(source, child, out);
    }
}

fn hardcoded_in_attr<'a>(source: &SourceFile, block: Node<'a>, out: &mut Vec<Node<'a>>) {
    if !empty_args_block(block) {
        return;
    }
    let Some(body) = block_body(block) else {
        return;
    };
    let stmts = group_stmts(body);
    if stmts.len() == 1 {
        if let Some(hit) = hardcoded_stmt(source, stmts[0]) {
            out.push(hit);
        }
    }
}

impl Cop for FactoryAssociationWithStrategy {
    fn name(&self) -> &'static str {
        "FactoryBot/FactoryAssociationWithStrategy"
    }

    fn default_include(&self) -> &'static [&'static str] {
        SPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["do_block", "block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !factory_or_trait(source, node) {
            return;
        }
        for hit in factory_hits(source, node) {
            let (line, col) = source.offset_to_line_col(hit.start_byte());
            diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
        }
    }
}

fn factory_hits<'a>(source: &SourceFile, node: Node<'a>) -> Vec<Node<'a>> {
    let Some(body) = block_body(node) else {
        return Vec::new();
    };
    let mut hits = Vec::new();
    for stmt in group_stmts(body) {
        if let Some(block) = stmt_block(stmt) {
            hardcoded_in_attr(source, block, &mut hits);
        }
        collect_transient(source, stmt, &mut hits);
    }
    hits.sort_by_key(|n| n.start_byte());
    hits.dedup_by_key(|n| n.id());
    hits
}

fn stmt_block(stmt: Node<'_>) -> Option<Node<'_>> {
    if matches!(stmt.kind(), "do_block" | "block") {
        Some(stmt)
    } else {
        call_block(stmt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        FactoryAssociationWithStrategy,
        "cops/factory_bot/factory_association_with_strategy"
    );
}
