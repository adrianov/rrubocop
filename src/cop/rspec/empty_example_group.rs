//! RSpec/EmptyExampleGroup — groups with no runnable examples.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, group_stmts, include_example_call,
    inside_example, is_example, is_example_group, is_group, method_loc,
};
use crate::cop::shared::{call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyExampleGroup;
const MSG: &str = "Empty example group detected.";

fn call_name<'a>(source: &'a SourceFile, stmt: Node<'_>) -> Option<&'a [u8]> {
    bare_rspec_call(source, stmt).or_else(|| call_method_name(source, stmt))
}

fn pending_or_skip(name: &[u8]) -> bool {
    matches!(name, b"pending" | b"skip" | b"xit" | b"xexample" | b"xspecify")
}

fn has_example(source: &SourceFile, name: &[u8], stmt: Node<'_>) -> bool {
    if is_example(name) || pending_or_skip(name) || include_example_call(name) {
        return true;
    }
    // Recurse into groups and into iterator blocks that define examples
    // (`{}.each_value { it ... }`), matching RuboCop EmptyExampleGroup.
    if !is_group(name) && call_block(stmt).is_none() {
        return false;
    }
    call_block(stmt)
        .and_then(block_body)
        .is_some_and(|inner| examples_in_body(source, inner))
}

fn examples_in_body(source: &SourceFile, body: Node<'_>) -> bool {
    group_stmts(body).into_iter().any(|stmt| stmt_has_example(source, stmt))
}

/// Recurse into `if`/`unless` so examples nested under conditionals count (RuboCop).
fn stmt_has_example(source: &SourceFile, stmt: Node<'_>) -> bool {
    match stmt.kind() {
        "call" | "command" => {
            call_name(source, stmt).is_some_and(|name| has_example(source, name, stmt))
        }
        "if" | "unless" | "elsif" | "else" | "then" | "begin" | "body_statement" => {
            let mut cur = stmt.walk();
            stmt.named_children(&mut cur)
                .any(|c| stmt_has_example(source, c))
        }
        _ => false,
    }
}

fn empty_group(source: &SourceFile, block: Node<'_>) -> bool {
    match block_body(block) {
        None => true,
        Some(body) => !examples_in_body(source, body),
    }
}

fn report_empty(
    cop: &EmptyExampleGroup,
    source: &SourceFile,
    call: Node<'_>,
    block: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = method_loc(source, call);
    let mut diag = cop.diagnostic(source, line, col, MSG.into());
    if push_replace(
        corrections,
        call.start_byte(),
        block.end_byte(),
        "",
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for EmptyExampleGroup {
    fn name(&self) -> &'static str {
        "RSpec/EmptyExampleGroup"
    }
    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }
    fn supports_autocorrect(&self) -> bool {
        true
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
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(call) = node.parent() else {
            return;
        };
        if call_block(call) != Some(node) {
            return;
        }
        // RuboCop ExampleGroups only — not shared_context / shared_examples.
        if !call_name(source, call).is_some_and(is_example_group) || inside_example(source, call) {
            return;
        }
        if !empty_group(source, node) {
            return;
        }
        report_empty(self, source, call, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyExampleGroup, "cops/rspec/empty_example_group");
}
