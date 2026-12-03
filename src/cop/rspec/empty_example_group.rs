//! RSpec/EmptyExampleGroup — groups with no runnable examples.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, inside_example, is_example, is_group,
};
use crate::cop::shared::{call_method_name, method_node, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyExampleGroup;
const MSG: &str = "Empty example group detected.";
const INCLUDES: &[&[u8]] = &[
    b"it_behaves_like", b"it_should_behave_like", b"include_examples", b"include_context",
];

fn group_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur).filter(|c| c.kind() != "comment").collect()
    } else {
        vec![body]
    }
}

fn call_name<'a>(source: &'a SourceFile, stmt: Node<'_>) -> Option<&'a [u8]> {
    bare_rspec_call(source, stmt).or_else(|| call_method_name(source, stmt))
}

fn pending_or_skip(name: &[u8]) -> bool {
    matches!(name, b"pending" | b"skip" | b"xit" | b"xexample" | b"xspecify")
}

fn examples_in_body(source: &SourceFile, body: Node<'_>) -> bool {
    for stmt in group_stmts(body) {
        if !matches!(stmt.kind(), "call" | "command") { continue; }
        let Some(name) = call_name(source, stmt) else { continue; };
        if is_example(name) || pending_or_skip(name) || INCLUDES.contains(&name) {
            return true;
        }
        if is_group(name) {
            if let Some(inner) = call_block(stmt).and_then(block_body) {
                if examples_in_body(source, inner) { return true; }
            }
        }
    }
    false
}

impl Cop for EmptyExampleGroup {
    fn name(&self) -> &'static str { "RSpec/EmptyExampleGroup" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn supports_autocorrect(&self) -> bool { true }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["do_block", "block"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(call) = node.parent() else { return; };
        if call_block(call) != Some(node) { return; }
        if !call_name(source, call).is_some_and(is_group) { return; }
        if inside_example(source, call) { return; }
        let empty = match block_body(node) {
            None => true,
            Some(body) => !examples_in_body(source, body),
        };
        if !empty { return; }
        let meth = method_node(call).unwrap_or(call);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        if push_replace(&mut corrections, call.start_byte(), node.end_byte(), "", self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyExampleGroup, "cops/rspec/empty_example_group");
}
