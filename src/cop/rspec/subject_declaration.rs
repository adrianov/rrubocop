//! RSpec/SubjectDeclaration — use `subject` instead of `let(:subject)`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, first_sym_arg};
use crate::cop::shared::method_node;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SubjectDeclaration;
const MSG: &str = "Use subject explicitly rather than using let";

impl Cop for SubjectDeclaration {
    fn name(&self) -> &'static str { "RSpec/SubjectDeclaration" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }
    fn interested_call_names(&self) -> &'static [&'static [u8]] { &[b"let", b"let!"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(method) = bare_rspec_call(source, node) else { return; };
        if method != b"let" && method != b"let!" { return; }
        if first_sym_arg(source, node) != Some(b"subject") { return; }
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SubjectDeclaration, "cops/rspec/subject_declaration");
}
