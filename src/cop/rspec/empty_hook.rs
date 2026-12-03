//! RSpec/EmptyHook — empty `before`/`after`/`around` blocks.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, block_body, is_hook};
use crate::cop::shared::{call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyHook;

const MSG: &str = "Empty hook detected.";

fn hook_call<'a>(source: &SourceFile, block: Node<'a>) -> Option<Node<'a>> {
    let call = block.parent()?;
    bare_rspec_call(source, call)
        .or_else(|| call_method_name(source, call))
        .filter(|n| is_hook(n))
        .map(|_| call)
}

fn body_empty(body: Node<'_>) -> bool {
    if matches!(body.kind(), "nil") {
        return true;
    }
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        return body
            .named_children(&mut cur)
            .all(|c| c.kind() == "comment");
    }
    false
}

fn strip_left_ws(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    while i > 0 && bytes[i - 1].is_ascii_whitespace() {
        i -= 1;
    }
    i
}

fn report(
    cop: &EmptyHook,
    source: &SourceFile,
    call: Node<'_>,
    block: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let start = strip_left_ws(source.as_bytes(), call.start_byte());
    let (line, col) = source.offset_to_line_col(call.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.into());
    if push_replace(corrections, start, block.end_byte(), "", cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for EmptyHook {
    fn name(&self) -> &'static str {
        "RSpec/EmptyHook"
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
        let Some(call) = hook_call(source, node) else {
            return;
        };
        if block_body(node).is_some_and(|b| !body_empty(b)) {
            return;
        }
        report(self, source, call, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyHook, "cops/rspec/empty_hook");
}
