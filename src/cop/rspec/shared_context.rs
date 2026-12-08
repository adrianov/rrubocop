//! RSpec/SharedContext — use shared_examples vs shared_context appropriately.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, is_example, is_let_helper, method_loc,
};
use crate::cop::shared::{call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SharedContext;
const MSG_EXAMPLES: &str = "Use `shared_examples` when you don't define context.";
const MSG_CONTEXT: &str = "Use `shared_context` when you don't define examples.";

fn is_context_helper(method: &[u8]) -> bool {
    is_let_helper(method) || matches!(method, b"before" | b"after" | b"around")
}

fn bare_or_call<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    bare_rspec_call(source, node).or_else(|| call_method_name(source, node))
}

/// RuboCop searches the whole shared group subtree for examples/setup.
fn subtree_has(source: &SourceFile, body: Node<'_>, pred: impl Fn(&[u8]) -> bool) -> bool {
    let mut found = false;
    crate::cop::shared::for_each_descendant(body, |n| {
        if found || !matches!(n.kind(), "call" | "command") {
            return;
        }
        if bare_or_call(source, n).is_some_and(|m| pred(m)) {
            found = true;
        }
    });
    found
}

fn has_examples(source: &SourceFile, body: Node<'_>) -> bool {
    subtree_has(source, body, is_example)
}

fn has_context(source: &SourceFile, body: Node<'_>) -> bool {
    subtree_has(source, body, is_context_helper)
}

fn mismatch_replacement(
    method: &[u8],
    has_ex: bool,
    has_ctx: bool,
) -> Option<(&'static str, &'static str)> {
    if matches!(method, b"shared_context") && has_ex && !has_ctx {
        return Some((MSG_EXAMPLES, "shared_examples"));
    }
    if matches!(method, b"shared_examples" | b"shared_examples_for") && has_ctx && !has_ex {
        return Some((MSG_CONTEXT, "shared_context"));
    }
    None
}

impl Cop for SharedContext {
    fn name(&self) -> &'static str {
        "RSpec/SharedContext"
    }
    fn supports_autocorrect(&self) -> bool {
        true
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
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((msg, repl)) = shared_context_offense(source, node) else {
            return;
        };
        let (line, col) = method_loc(source, node);
        let mut diag = self.diagnostic(source, line, col, msg.into());
        let meth = crate::cop::shared::method_node(node).unwrap_or(node);
        if push_replace(&mut corrections, meth.start_byte(), meth.end_byte(), repl, self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

fn shared_context_offense(
    source: &SourceFile,
    node: Node<'_>,
) -> Option<(&'static str, &'static str)> {
    let method = bare_rspec_call(source, node).or_else(|| call_method_name(source, node))?;
    let body = call_block(node).and_then(block_body)?;
    mismatch_replacement(method, has_examples(source, body), has_context(source, body))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SharedContext, "cops/rspec/shared_context");
}