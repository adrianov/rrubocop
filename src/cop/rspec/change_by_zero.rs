//! RSpec/ChangeByZero — prefer `not_to change` over `.by(0)`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, is_runner};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_bytes, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ChangeByZero;
const CHANGE: &[&[u8]] = &[b"change", b"a_block_changing", b"changing"];

fn zero_by_change<'a>(source: &SourceFile, by: Node<'a>) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    let args = argument_nodes(by);
    if args.first().map(|a| a.kind()) != Some("integer") || node_bytes(source, args[0]) != b"0" {
        return None;
    }
    if call_method_name(source, by) != Some(b"by") { return None; }
    let change = call_receiver(by)?;
    if !call_method_name(source, change).is_some_and(|m| CHANGE.contains(&m)) { return None; }
    let _runner = by.parent()?;
    // parent of `by` call is often the chained call under runner arg — walk up
    // Structure: expect{}.to(change(...).by(0)) — by's parent may be argument list
    // Better: find runner as ancestor
    let mut cur = Some(by);
    let mut change_node = change;
    let mut runner_node = None;
    while let Some(n) = cur {
        if matches!(n.kind(), "call" | "command") {
            if let Some(m) = call_method_name(source, n) {
                if is_runner(m) {
                    runner_node = Some(n);
                    break;
                }
                if CHANGE.contains(&m) { change_node = n; }
            }
        }
        cur = n.parent();
    }
    let runner = runner_node?;
    if call_method_name(source, runner) != Some(b"to") { return None; }
    Some((runner, change_node, by))
}

impl Cop for ChangeByZero {
    fn name(&self) -> &'static str { "RSpec/ChangeByZero" }
    fn supports_autocorrect(&self) -> bool { true }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }
    fn interested_call_names(&self) -> &'static [&'static [u8]] { &[b"by"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((runner, change, by)) = zero_by_change(source, node) else { return; };
        let method = call_method_name(source, change).unwrap_or(b"change");
        let msg = format!(
            "Prefer `not_to change` over `to {}.by(0)`.",
            String::from_utf8_lossy(method)
        );
        let (line, col) = source.offset_to_line_col(change.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        let runner_meth = method_node(runner).unwrap_or(runner);
        if push_replace(&mut corrections, runner_meth.start_byte(), runner_meth.end_byte(), "not_to", self.name()) {
            // remove .by(0)
            let start = method_node(by).map(|m| m.start_byte().saturating_sub(1)).unwrap_or(by.start_byte());
            push_replace(&mut corrections, start, by.end_byte(), "", self.name());
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ChangeByZero, "cops/rspec/change_by_zero");
}
