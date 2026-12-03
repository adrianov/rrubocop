//! RSpec/ReceiveNever — `not_to receive` instead of `.never`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, is_expectation, method_loc};
use crate::cop::shared::{call_method_name, call_receiver, method_node, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ReceiveNever;

const MSG: &str = "Use `not_to receive` instead of `never`.";

fn chain_has_receive(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = Some(node);
    while let Some(n) = cur {
        if call_method_name(source, n) == Some(b"receive") {
            return true;
        }
        cur = call_receiver(n);
    }
    false
}

fn is_expect_receiver(source: &SourceFile, recv: Node<'_>) -> bool {
    if call_method_name(source, recv) == Some(b"expect") {
        return true;
    }
    if recv.kind() == "identifier" {
        let b = node_bytes(source, recv);
        return b == b"is_expected" || b == b"expect";
    }
    call_method_name(source, recv).is_some_and(is_expectation)
}

fn ancestor_to_expect<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut p = node.parent();
    while let Some(cur) = p {
        if matches!(cur.kind(), "call" | "command")
            && call_method_name(source, cur) == Some(b"to")
            && call_receiver(cur).is_some_and(|r| is_expect_receiver(source, r))
        {
            return Some(cur);
        }
        p = cur.parent();
    }
    None
}

fn apply_never_fix(
    corrections: &mut Option<&mut Vec<Correction>>,
    cop_name: &'static str,
    to_node: Node<'_>,
    never: Node<'_>,
) -> bool {
    let to_meth = method_node(to_node).unwrap_or(to_node);
    if !push_replace(corrections, to_meth.start_byte(), to_meth.end_byte(), "not_to", cop_name) {
        return false;
    }
    let meth = method_node(never).unwrap_or(never);
    let dot = meth.start_byte().saturating_sub(1);
    push_replace(corrections, dot, meth.end_byte(), "", cop_name);
    true
}

impl Cop for ReceiveNever {
    fn name(&self) -> &'static str {
        "RSpec/ReceiveNever"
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
        &[b"never"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if call_method_name(source, node) != Some(b"never") || !chain_has_receive(source, node) {
            return;
        }
        let Some(to_node) = ancestor_to_expect(source, node) else {
            return;
        };
        let (line, col) = method_loc(source, node);
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        if apply_never_fix(&mut corrections, self.name(), to_node, node) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ReceiveNever, "cops/rspec/receive_never");
}