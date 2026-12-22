//! FactoryBot/IdSequence — do not sequence the `id` attribute.

use tree_sitter::Node;

use super::support::{FACTORY_INCLUDE, factory_bot_const};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct IdSequence;

const MSG: &str = "Do not create a sequence for an id attribute";

fn id_sequence(source: &SourceFile, node: Node<'_>) -> bool {
    if call_method_name(source, node) != Some(b"sequence") {
        return false;
    }
    if let Some(recv) = call_receiver(node) {
        if !factory_bot_const(source, recv) {
            return false;
        }
    }
    argument_nodes(node)
        .first()
        .is_some_and(|a| matches!(a.kind(), "simple_symbol" | "symbol") && {
            let raw = node_bytes(source, *a);
            raw.strip_prefix(b":").unwrap_or(raw) == b"id"
        })
}

fn whole_lines(source: &SourceFile, start: usize, end: usize) -> (usize, usize) {
    let bytes = source.as_bytes();
    let mut lo = start;
    while lo > 0 && bytes[lo - 1] != b'\n' {
        lo -= 1;
    }
    let mut hi = end;
    while hi < bytes.len() && bytes[hi] != b'\n' {
        hi += 1;
    }
    if hi < bytes.len() {
        hi += 1;
    }
    (lo, hi)
}

impl Cop for IdSequence {
    fn name(&self) -> &'static str {
        "FactoryBot/IdSequence"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        FACTORY_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"sequence"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !id_sequence(source, node) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        let (lo, hi) = whole_lines(source, node.start_byte(), node.end_byte());
        if push_replace(&mut corrections, lo, hi, "", self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(IdSequence, "cops/factory_bot/id_sequence");
}
