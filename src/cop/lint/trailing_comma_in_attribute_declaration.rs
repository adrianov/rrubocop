//! Lint/TrailingCommaInAttributeDeclaration — `attr_reader :foo,` nullifies the
//! next method definition by turning it into an argument.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/trailing_comma_in_attribute_declaration.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/TrailingCommaInAttributeDeclaration.
pub struct TrailingCommaInAttributeDeclaration;

const MSG: &str = "Avoid leaving a trailing comma in attribute declarations.";
const NAMES: [&[u8]; 4] = [b"attr", b"attr_reader", b"attr_writer", b"attr_accessor"];

/// Byte of the `,` that trails the second-to-last argument (the def).
fn trailing_comma_byte(node: Node<'_>) -> Option<usize> {
    let args = argument_nodes(node);
    if args.last()?.kind() != "method" {
        return None;
    }
    let before_last = args.get(args.len().checked_sub(2)?)?;
    let after = args.last()?.start_byte();
    last_comma_between(node, before_last.end_byte(), after)
}

/// Last `,` byte positioned in `[from, to)` among the arguments children.
fn last_comma_between(node: Node<'_>, from: usize, to: usize) -> Option<usize> {
    let args_node = node.child_by_field_name("arguments")?;
    let mut cur = args_node.walk();
    let commas: Vec<usize> = args_node
        .children(&mut cur)
        .filter(|c| c.kind() == ",")
        .map(|c| c.start_byte())
        .filter(|&byte| byte >= from && byte < to)
        .collect();
    commas.last().copied()
}

impl Cop for TrailingCommaInAttributeDeclaration {
    fn name(&self) -> &'static str {
        "Lint/TrailingCommaInAttributeDeclaration"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &NAMES
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if call_receiver_present(node) {
            return;
        }
        if !NAMES.contains(&call_method_name(source, node).unwrap_or(b"")) {
            return;
        }
        let Some(byte) = trailing_comma_byte(node) else {
            return;
        };
        if !on_trailing_comma(source, node, byte) {
            return;
        }
        let (line, col) = source.offset_to_line_col(byte);
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if push_comma_removal(corrections.as_deref_mut(), byte, self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

fn push_comma_removal(
    corrections: Option<&mut Vec<Correction>>,
    byte: usize,
    cop: &'static str,
) -> bool {
    match corrections {
        Some(corr) => {
            corr.push(Correction {
                start: byte,
                end: byte + 1,
                replacement: String::new(),
                cop_name: cop,
                cop_index: 0,
            });
            true
        }
        None => false,
    }
}

fn call_receiver_present(node: Node<'_>) -> bool {
    node.child_by_field_name("receiver").is_some()
}

/// The reported byte offset must sit exactly on a `,`.
fn on_trailing_comma(source: &SourceFile, node: Node<'_>, byte: usize) -> bool {
    node_bytes(source, node)[byte - node.start_byte()] == b','
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        TrailingCommaInAttributeDeclaration,
        "cops/lint/trailing_comma_in_attribute_declaration"
    );
}
