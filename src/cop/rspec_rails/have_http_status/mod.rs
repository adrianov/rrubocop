//! RSpecRails/HaveHttpStatus — prefer `have_http_status` over status equality.

mod detect;

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{argument_nodes, node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;
use detect::{match_offense, Hit};

pub struct HaveHttpStatus;

fn report(
    cop: &HaveHttpStatus,
    source: &SourceFile,
    node: Node<'_>,
    hit: Hit<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let runner_s = std::str::from_utf8(hit.runner).unwrap_or("to");
    let resp = node_text(source, hit.response);
    let prefer = format!(
        "expect({resp}).{runner_s} have_http_status({})",
        hit.status
    );
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Prefer `{prefer}` over `{}`.", node_text(source, node)),
    );
    if apply_fix(cop, source, hit, corrections) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn apply_fix(
    cop: &HaveHttpStatus,
    source: &SourceFile,
    hit: Hit<'_>,
    corrections: &mut Option<&mut Vec<Correction>>,
) -> bool {
    let status_arg = argument_nodes(hit.matcher)[0];
    let meth = crate::cop::shared::method_node(hit.matcher).unwrap_or(hit.matcher);
    let a = push_replace(
        corrections,
        hit.status_call.start_byte(),
        hit.status_call.end_byte(),
        node_text(source, hit.response),
        cop.name(),
    );
    let b = push_replace(
        corrections,
        meth.start_byte(),
        meth.end_byte(),
        "have_http_status",
        cop.name(),
    );
    let c = push_replace(
        corrections,
        status_arg.start_byte(),
        status_arg.end_byte(),
        hit.status,
        cop.name(),
    );
    a && b && c
}

impl Cop for HaveHttpStatus {
    fn name(&self) -> &'static str {
        "RSpecRails/HaveHttpStatus"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to", b"to_not", b"not_to"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(hit) = match_offense(source, node, config) else {
            return;
        };
        report(self, source, node, hit, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HaveHttpStatus, "cops/rspec_rails/have_http_status");
}
