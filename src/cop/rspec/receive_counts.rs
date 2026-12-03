//! RSpec/ReceiveCounts — `.once` / `.twice` instead of `.exactly(n).times`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_bytes, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ReceiveCounts;

fn count_matcher<'a>(source: &SourceFile, times: Node<'a>) -> Option<(Node<'a>, &'static str, &'static str)> {
    if call_method_name(source, times) != Some(b"times") { return None; }
    let recv = call_receiver(times)?;
    let m = call_method_name(source, recv)?;
    if m != b"exactly" && m != b"at_least" && m != b"at_most" { return None; }
    let args = argument_nodes(recv);
    let count = match node_bytes(source, *args.first()?) {
        b"1" => 1u8,
        b"2" => 2,
        _ => return None,
    };
    let (repl, label) = match (m, count) {
        (b"exactly", 1) => (".once", "exactly(1).times"),
        (b"exactly", 2) => (".twice", "exactly(2).times"),
        (b"at_least", 1) => (".at_least(:once)", "at_least(1).times"),
        (b"at_most", 1) => (".at_most(:once)", "at_most(1).times"),
        _ => return None,
    };
    Some((recv, repl, label))
}

impl Cop for ReceiveCounts {
    fn name(&self) -> &'static str { "RSpec/ReceiveCounts" }
    fn supports_autocorrect(&self) -> bool { true }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }
    fn interested_call_names(&self) -> &'static [&'static [u8]] { &[b"times"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((exactly, repl, label)) = count_matcher(source, node) else { return; };
        let meth = method_node(exactly).unwrap_or(exactly);
        let start = meth.start_byte();
        let (line, col) = source.offset_to_line_col(start);
        let short = repl.trim_start_matches('.');
        let mut diag = self.diagnostic(
            source, line, col,
            format!("Use `.{short}` instead of `{label}`."),
        );
        if push_replace(&mut corrections, start.saturating_sub(1).max(exactly.start_byte().saturating_sub(1)), node.end_byte(), repl, self.name()) {
            // replace from dot before exactly through times
            diag.corrected = true;
        }
        // fix start: include leading dot
        let _ = method_node;
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ReceiveCounts, "cops/rspec/receive_counts");
}
