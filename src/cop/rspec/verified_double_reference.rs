//! RSpec/VerifiedDoubleReference — prefer constant class refs.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct VerifiedDoubleReference;
const MSG: &str = "Use a constant class reference for verified doubles. String references are not verifying unless the class is loaded.";
const NAMES: &[&[u8]] = &[
    b"instance_double", b"class_double", b"object_double",
    b"instance_spy", b"class_spy", b"object_spy",
];

impl Cop for VerifiedDoubleReference {
    fn name(&self) -> &'static str { "RSpec/VerifiedDoubleReference" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(method) = call_method_name(source, node) else { return; };
        if !NAMES.contains(&method) || call_receiver(node).is_some() { return; }
        let Some(first) = argument_nodes(node).into_iter().next() else { return; };
        if !matches!(first.kind(), "string" | "raw_string") { return; }
        let (line, col) = source.offset_to_line_col(first.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(VerifiedDoubleReference, "cops/rspec/verified_double_reference");
}
