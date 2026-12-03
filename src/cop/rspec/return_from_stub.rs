//! RSpec/ReturnFromStub — `and_return` vs block for static stub values.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::call_method_name;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ReturnFromStub;

const MSG: &str = "Use `and_return` for static values.";

fn block_has_receive_stub(source: &SourceFile, block: Node<'_>) -> bool {
    let Some(call) = block.parent() else {
        return false;
    };
    matches!(call.kind(), "call" | "command")
        && call_method_name(source, call) == Some(b"receive")
}

fn stmt_nodes(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .filter(|n| n.kind() != "comment")
            .collect()
    } else {
        vec![body]
    }
}

fn static_node(node: Node<'_>) -> bool {
    match node.kind() {
        "string" | "raw_string" | "integer" | "float" | "true" | "false" | "nil"
        | "simple_symbol" | "symbol" | "constant" | "scope_resolution" | "array"
        | "hash" | "bare_hash" => true,
        "parenthesized_statements" | "statements" => {
            let kids = stmt_nodes(node);
            kids.len() == 1 && static_node(kids[0])
        }
        _ => false,
    }
}

fn static_block_body(block: Node<'_>) -> bool {
    block
        .child_by_field_name("body")
        .is_some_and(|b| static_node(b) || stmt_nodes(b).iter().all(|n| static_node(*n)))
}

impl Cop for ReturnFromStub {
    fn name(&self) -> &'static str {
        "RSpec/ReturnFromStub"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["do_block", "block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if config.get_str("EnforcedStyle", "and_return") != "and_return" {
            return;
        }
        if !block_has_receive_stub(source, node) || !static_block_body(node) {
            return;
        }
        let brace = node.child_by_field_name("begin").unwrap_or(node);
        let (line, col) = source.offset_to_line_col(brace.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ReturnFromStub, "cops/rspec/return_from_stub");
}