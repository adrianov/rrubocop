//! RSpec/ReceiveCounts — `.once` / `.twice` instead of `.exactly(n).times`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, chain_has_receive, method_loc, method_span};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, node_bytes, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ReceiveCounts;

fn count_digit(source: &SourceFile, recv: Node<'_>) -> Option<u8> {
    match node_bytes(source, *argument_nodes(recv).first()?) {
        b"1" => Some(1),
        b"2" => Some(2),
        _ => None,
    }
}

fn count_replacement(m: &[u8], count: u8) -> Option<(&'static str, &'static str)> {
    match (m, count) {
        (b"exactly", 1) => Some((".once", "exactly(1).times")),
        (b"exactly", 2) => Some((".twice", "exactly(2).times")),
        (b"at_least", 1) => Some((".at_least(:once)", "at_least(1).times")),
        (b"at_most", 1) => Some((".at_most(:once)", "at_most(1).times")),
        _ => None,
    }
}

fn count_matcher<'a>(
    source: &SourceFile,
    times: Node<'a>,
) -> Option<(Node<'a>, &'static str, &'static str)> {
    if call_method_name(source, times) != Some(b"times") {
        return None;
    }
    let recv = call_receiver(times)?;
    // RuboCop only flags `.exactly(n).times` on a `receive` stub chain.
    if !chain_has_receive(source, recv) {
        return None;
    }
    let m = call_method_name(source, recv)?;
    let (repl, label) = count_replacement(m, count_digit(source, recv)?)?;
    Some((recv, repl, label))
}

fn report(
    cop: &ReceiveCounts,
    source: &SourceFile,
    times: Node<'_>,
    exactly: Node<'_>,
    repl: &str,
    label: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = method_loc(source, exactly);
    let short = repl.trim_start_matches('.');
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Use `.{short}` instead of `{label}`."),
    );
    if push_replace(
        corrections,
        method_span(exactly)
            .0
            .saturating_sub(1)
            .max(exactly.start_byte().saturating_sub(1)),
        times.end_byte(),
        repl,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for ReceiveCounts {
    fn name(&self) -> &'static str {
        "RSpec/ReceiveCounts"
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
    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"times"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((exactly, repl, label)) = count_matcher(source, node) else {
            return;
        };
        report(
            self,
            source,
            node,
            exactly,
            repl,
            label,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ReceiveCounts, "cops/rspec/receive_counts");
}
