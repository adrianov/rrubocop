//! RSpec/SharedContext — use shared_examples vs shared_context appropriately.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, is_example, is_let_helper,
};
use crate::cop::shared::{call_method_name, method_node, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SharedContext;
const MSG_EXAMPLES: &str = "Use `shared_examples` when you don't define context.";
const MSG_CONTEXT: &str = "Use `shared_context` when you don't define examples.";

fn group_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements") {
        let mut cur = body.walk();
        body.named_children(&mut cur).filter(|c| c.kind() != "comment").collect()
    } else {
        vec![body]
    }
}

fn has_examples(source: &SourceFile, body: Node<'_>) -> bool {
    group_stmts(body).iter().any(|s| {
        matches!(s.kind(), "call" | "command")
            && bare_rspec_call(source, *s).is_some_and(is_example)
    })
}

fn has_context(source: &SourceFile, body: Node<'_>) -> bool {
    group_stmts(body).iter().any(|s| {
        matches!(s.kind(), "call" | "command")
            && bare_rspec_call(source, *s).is_some_and(|n| is_let_helper(n) || matches!(n, b"before" | b"after" | b"around"))
    })
}

impl Cop for SharedContext {
    fn name(&self) -> &'static str { "RSpec/SharedContext" }
    fn supports_autocorrect(&self) -> bool { true }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(method) = bare_rspec_call(source, node).or_else(|| {
            call_method_name(source, node)
        }) else { return; };
        let Some(body) = call_block(node).and_then(block_body) else { return; };
        let (msg, repl) = if matches!(method, b"shared_context") && has_examples(source, body) && !has_context(source, body) {
            (MSG_EXAMPLES, "shared_examples")
        } else if matches!(method, b"shared_examples" | b"shared_examples_for")
            && has_context(source, body)
            && !has_examples(source, body)
        {
            (MSG_CONTEXT, "shared_context")
        } else {
            return;
        };
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg.into());
        if push_replace(&mut corrections, meth.start_byte(), meth.end_byte(), repl, self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SharedContext, "cops/rspec/shared_context");
}
