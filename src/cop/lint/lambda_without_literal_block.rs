//! Lint/LambdaWithoutLiteralBlock — `lambda(&proc { })` deprecation.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/lambda_without_literal_block.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/LambdaWithoutLiteralBlock.
pub struct LambdaWithoutLiteralBlock;

const MSG: &str =
    "lambda without a literal block is deprecated; use the proc without lambda instead.";

fn has_literal_block(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| matches!(c.kind(), "block" | "do_block"))
}

fn symbol_proc_argument(args: &[Node<'_>]) -> bool {
    matches!(args, [arg]
        if arg.kind() == "block_argument"
            && arg.named_child(0).is_some_and(|c| c.kind() == "simple_symbol"))
}

fn report(
    cop: &LambdaWithoutLiteralBlock,
    source: &SourceFile,
    node: Node<'_>,
    argument: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    // `node.first_argument.source.delete('&')` parity: drop every `&`.
    let arg_text = String::from_utf8_lossy(&source.as_bytes()[argument.start_byte()..argument.end_byte()])
        .replace('&', "");
    if push_replace(
        &mut corrections,
        node.start_byte(),
        node.end_byte(),
        arg_text,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for LambdaWithoutLiteralBlock {
    fn name(&self) -> &'static str {
        "Lint/LambdaWithoutLiteralBlock"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false // Enabled: pending
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"lambda"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if call_method_name(source, node) != Some(b"lambda".as_slice()) {
            return;
        }
        if has_literal_block(node) {
            return;
        }
        let args = argument_nodes(node);
        let Some(argument) = args.first().copied() else {
            return;
        };
        if symbol_proc_argument(&args) {
            return;
        }
        report(self, source, node, argument, diagnostics, corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(LambdaWithoutLiteralBlock, "cops/lint/lambda_without_literal_block");
}
