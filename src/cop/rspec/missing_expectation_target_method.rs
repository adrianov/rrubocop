//! RSpec/MissingExpectationTargetMethod — use `.to` / `.not_to` on expectations.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MissingExpectationTargetMethod;

const MSG: &str = "Use `.to`, `.not_to` or `.to_not` to set an expectation.";
const RUNNERS: &[&[u8]] = &[b"to", b"not_to", b"to_not"];
const EXPECTATIONS: &[&[u8]] = &[b"expect", b"is_expected"];

fn is_expect_call(source: &SourceFile, recv: Node<'_>) -> bool {
    if matches!(recv.kind(), "do_block" | "block") {
        return recv.parent().is_some_and(|p| {
            call_method_name(source, p) == Some(b"expect") && call_receiver(p).is_none()
        });
    }
    call_method_name(source, recv).is_some_and(|m| EXPECTATIONS.contains(&m))
        && call_receiver(recv).is_none()
}

impl Cop for MissingExpectationTargetMethod {
    fn name(&self) -> &'static str {
        "RSpec/MissingExpectationTargetMethod"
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
        let Some(method) = call_method_name(source, node) else {
            return;
        };
        if RUNNERS.contains(&method) {
            return;
        }
        let Some(recv) = call_receiver(node) else {
            return;
        };
        if !is_expect_call(source, recv) {
            return;
        }
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        MissingExpectationTargetMethod,
        "cops/rspec/missing_expectation_target_method"
    );
}