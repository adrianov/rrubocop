//! Style/SuperArguments — bare `super` when the signature is identical.

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod matching;
mod params;

use matching::matching;

pub struct SuperArguments;

const MSG: &str = "Call `super` without arguments and parentheses when the signature is identical.";
const MSG_INLINE_BLOCK: &str = "Call `super` without arguments and parentheses when all positional and keyword arguments are forwarded.";

const METHOD_KINDS: [&str; 2] = ["method", "singleton_method"];
pub(super) const BLOCK_KINDS: [&str; 2] = ["block", "do_block"];

/// A block only hides the def unless the block's own call is this `super`
/// (`super(x) { … }`); in tree-sitter the call owns the block as its parent.
fn block_hides_def(node: Node<'_>, block: Node<'_>) -> Option<()> {
    let call = block.parent()?;
    if !matches!(call.kind(), "call" | "command" | "command_call") || call.id() != node.id() {
        return None;
    }
    Some(())
}

/// The enclosing method definition.
fn enclosing_def<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let mut current = node.parent()?;
    loop {
        match current.kind() {
            k if METHOD_KINDS.contains(&k) => return Some(current),
            k if BLOCK_KINDS.contains(&k) => {
                block_hides_def(node, current)?;
                current = current.parent()?;
            }
            _ => current = current.parent()?,
        }
    }
}

fn super_report(
    cop: &SuperArguments,
    source: &SourceFile,
    start: usize,
    end: usize,
    msg: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, msg.to_string());
    diag.highlight_length = end - start;
    if let Some(corr) = corrections.as_deref_mut() {
        corr.push(Correction {
            start,
            end,
            replacement: "super".into(),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for SuperArguments {
    fn name(&self) -> &'static str {
        "Style/SuperArguments"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"super"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(def) = enclosing_def(node) else {
            return;
        };
        let Some((msg, start, end)) = matching(source, node, def) else {
            return;
        };
        super_report(self, source, start, end, msg, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SuperArguments, "cops/style/super_arguments");
}
