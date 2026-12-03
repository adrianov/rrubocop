//! RSpec/SpecFilePathSuffix — spec files should end with `_spec.rb`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, is_example_group, is_top_level_group,
};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SpecFilePathSuffix;
const MSG: &str = "Spec path should end with `_spec.rb`.";

impl Cop for SpecFilePathSuffix {
    fn name(&self) -> &'static str { "RSpec/SpecFilePathSuffix" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(name) = bare_rspec_call(source, node) else { return; };
        if !is_example_group(name) || !is_top_level_group(source, node) { return; }
        if source.path_str().ends_with("_spec.rb") { return; }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SpecFilePathSuffix, "cops/rspec/spec_file_path_suffix");
}
