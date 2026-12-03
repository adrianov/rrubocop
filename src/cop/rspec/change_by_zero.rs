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

fn is_zero_by_call(source: &SourceFile, by: Node<'_>) -> bool {
    call_method_name(source, by) == Some(b"by")
        && argument_nodes(by)
            .first()
            .is_some_and(|a| a.kind() == "integer" && node_bytes(source, *a) == b"0")
}

fn update_change_chain<'a>(
    source: &SourceFile,
    n: Node<'a>,
    change_node: &mut Node<'a>,
) -> Option<Node<'a>> {
    if !matches!(n.kind(), "call" | "command") {
        return None;
    }
    let m = call_method_name(source, n)?;
    if is_runner(m) {
        return Some(n);
    }
    if CHANGE.contains(&m) {
        *change_node = n;
    }
    None
}

fn runner_from_by<'a>(source: &SourceFile, by: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let mut change_node = call_receiver(by)?;
    if !call_method_name(source, change_node).is_some_and(|m| CHANGE.contains(&m)) {
        return None;
    }
    let mut cur = Some(by);
    let mut runner_node = None;
    while let Some(n) = cur {
        if let Some(runner) = update_change_chain(source, n, &mut change_node) {
            runner_node = Some(runner);
            break;
        }
        cur = n.parent();
    }
    let runner = runner_node?;
    (call_method_name(source, runner) == Some(b"to")).then_some((runner, change_node))
}

fn apply_by_zero_fix(
    corrections: &mut Option<&mut Vec<Correction>>,
    cop_name: &'static str,
    runner: Node<'_>,
    by: Node<'_>,
) -> bool {
    let runner_meth = method_node(runner).unwrap_or(runner);
    if !push_replace(
        corrections,
        runner_meth.start_byte(),
        runner_meth.end_byte(),
        "not_to",
        cop_name,
    ) {
        return false;
    }
    push_replace(
        corrections,
        method_node(by)
            .map(|m| m.start_byte().saturating_sub(1))
            .unwrap_or(by.start_byte()),
        by.end_byte(),
        "",
        cop_name,
    );
    true
}

fn zero_by_change<'a>(
    source: &SourceFile,
    by: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    if !is_zero_by_call(source, by) {
        return None;
    }
    let (runner, change) = runner_from_by(source, by)?;
    Some((runner, change, by))
}

impl Cop for ChangeByZero {
    fn name(&self) -> &'static str {
        "RSpec/ChangeByZero"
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
        &[b"by"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((runner, change, by)) = zero_by_change(source, node) else {
            return;
        };
        let method = call_method_name(source, change).unwrap_or(b"change");
        let msg = format!(
            "Prefer `not_to change` over `to {}.by(0)`.",
            String::from_utf8_lossy(method)
        );
        let (line, col) = source.offset_to_line_col(change.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        if apply_by_zero_fix(&mut corrections, self.name(), runner, by) {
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