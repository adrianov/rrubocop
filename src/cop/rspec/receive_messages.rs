//! RSpec/ReceiveMessages — merge multiple `receive` stubs with `receive_messages`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, is_group, is_hook};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ReceiveMessages;

fn group_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .filter(|c| c.kind() != "comment")
            .collect()
    } else {
        vec![body]
    }
}

fn find_receive<'a>(source: &SourceFile, mut node: Node<'a>) -> Option<Node<'a>> {
    for _ in 0..8 {
        if call_method_name(source, node) == Some(b"receive") {
            return Some(node);
        }
        node = call_receiver(node)?;
    }
    None
}

fn allow_and_return(source: &SourceFile, stmt: Node<'_>) -> Option<(Vec<u8>, Vec<u8>)> {
    if call_method_name(source, stmt) != Some(b"to") {
        return None;
    }
    let allow = call_receiver(stmt)?;
    if call_method_name(source, allow) != Some(b"allow") {
        return None;
    }
    let obj = argument_nodes(allow).into_iter().next()?;
    let chain = argument_nodes(stmt).into_iter().next()?;
    if call_method_name(source, chain) != Some(b"and_return") {
        return None;
    }
    let receive = find_receive(source, chain)?;
    let sym = argument_nodes(receive).into_iter().next()?;
    Some((node_bytes(source, obj).to_vec(), node_bytes(source, sym).to_vec()))
}

fn report_duplicates(
    source: &SourceFile,
    stmts: &[Node<'_>],
    cop: &ReceiveMessages,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut buckets: std::collections::HashMap<Vec<u8>, Vec<(usize, usize, Vec<u8>)>> =
        std::collections::HashMap::new();
    for stmt in stmts {
        let Some((obj, sym)) = allow_and_return(source, *stmt) else {
            continue;
        };
        let line = source.offset_to_line_col(stmt.start_byte()).0;
        buckets
            .entry(obj)
            .or_default()
            .push((stmt.start_byte(), line, sym));
    }
    for items in buckets.values() {
        if items.len() < 2 {
            continue;
        }
        let mut uniq: Vec<(usize, usize, Vec<u8>)> = Vec::new();
        for item in items {
            if uniq.iter().all(|(_, _, s)| s != &item.2) {
                uniq.push(item.clone());
            }
        }
        if uniq.len() < 2 {
            continue;
        }
        let lines: Vec<_> = uniq.iter().map(|(_, l, _)| *l).collect();
        for (start, line, _) in uniq.iter().skip(1) {
            let other: Vec<_> = lines
                .iter()
                .filter(|l| **l != *line)
                .map(|l| l.to_string())
                .collect();
            let (row, col) = source.offset_to_line_col(*start);
            diagnostics.push(cop.diagnostic(
                source,
                row,
                col,
                format!(
                    "Use `receive_messages` instead of multiple stubs on lines {}.",
                    other.join(", ")
                ),
            ));
        }
    }
}

fn block_inner(block: Node<'_>) -> Option<Node<'_>> {
    block.child_by_field_name("body").or_else(|| {
        let mut cur = block.walk();
        block
            .named_children(&mut cur)
            .find(|c| matches!(c.kind(), "body_statement" | "block_body" | "statements"))
    })
}

impl Cop for ReceiveMessages {
    fn name(&self) -> &'static str {
        "RSpec/ReceiveMessages"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "do_block", "block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !matches!(node.kind(), "do_block" | "block") {
            return;
        }
        let Some(parent) = node.parent() else {
            return;
        };
        if !matches!(parent.kind(), "call" | "command") {
            return;
        }
        let method = bare_rspec_call(source, parent)
            .or_else(|| call_method_name(source, parent))
            .unwrap_or(b"");
        if !is_group(method) && !is_hook(method) {
            return;
        }
        let Some(body) = block_inner(node) else {
            return;
        };
        report_duplicates(source, &group_stmts(body), self, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ReceiveMessages, "cops/rspec/receive_messages");
}
