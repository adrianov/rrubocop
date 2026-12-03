//! RSpec/HooksBeforeExamples — hooks must precede examples in a group.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, is_group,
};
use crate::cop::shared::{call_method_name, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct HooksBeforeExamples;

fn is_hook(name: &[u8]) -> bool {
    matches!(
        name,
        b"before"
            | b"after"
            | b"around"
            | b"prepend_before"
            | b"append_before"
            | b"prepend_after"
            | b"append_after"
    )
}

fn body_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .filter(|n| n.kind() != "comment")
            .collect()
    } else {
        vec![body]
    }
}

fn example_marker(source: &SourceFile, stmt: Node<'_>) -> bool {
    if !matches!(stmt.kind(), "call" | "command") {
        return false;
    }
    if bare_rspec_call(source, stmt).is_some_and(|n| {
        crate::cop::rspec::helpers::is_example(n) || is_group(n)
    }) {
        return call_block(stmt).is_some();
    }
    matches!(
        call_method_name(source, stmt),
        Some(
            b"include_examples"
                | b"include_context"
                | b"it_behaves_like"
                | b"it_should_behave_like"
        )
    )
}

fn check_body(source: &SourceFile, body: Node<'_>, cop: &HooksBeforeExamples, diagnostics: &mut Vec<Diagnostic>) {
    let stmts = body_stmts(body);
    if stmts.len() < 2 {
        return;
    }
    let Some(pos) = stmts.iter().position(|s| example_marker(source, *s)) else {
        return;
    };
    for stmt in &stmts[pos + 1..] {
        if !matches!(stmt.kind(), "call" | "command") {
            continue;
        }
        let Some(name) = bare_rspec_call(source, *stmt).filter(|n| is_hook(n)) else {
            continue;
        };
        let meth = method_node(*stmt).unwrap_or(*stmt);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        let hook = std::str::from_utf8(name).unwrap_or("before");
        diagnostics.push(cop.diagnostic(
            source,
            line,
            col,
            format!("Move `{hook}` above the examples in the group."),
        ));
    }
}

impl Cop for HooksBeforeExamples {
    fn name(&self) -> &'static str {
        "RSpec/HooksBeforeExamples"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(method) = bare_rspec_call(source, node) else {
            return;
        };
        if !is_group(method) {
            return;
        }
        let Some(body) = call_block(node).and_then(block_body) else {
            return;
        };
        check_body(source, body, self, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HooksBeforeExamples, "cops/rspec/hooks_before_examples");
}