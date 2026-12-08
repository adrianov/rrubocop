//! RSpec/VariableName — snake_case for let/subject names.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, first_sym_arg, inside_spec_group, is_let_helper,
};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct VariableName;
const MSG: &str = "Use snake_case for variable names.";

fn is_snake(name: &[u8]) -> bool {
    let body = name.strip_suffix(b"?").or_else(|| name.strip_suffix(b"!")).unwrap_or(name);
    !body.is_empty()
        && body[0].is_ascii_lowercase()
        && body
            .iter()
            .all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

impl Cop for VariableName {
    fn name(&self) -> &'static str { "RSpec/VariableName" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(method) = bare_rspec_call(source, node) else { return; };
        if !is_let_helper(method) || !inside_spec_group(source, node) {
            return;
        }
        let Some(name) = first_sym_arg(source, node) else { return; };
        if is_snake(name) { return; }
        // approximate column on the name arg
        let (line, col) = source.offset_to_line_col(
            crate::cop::shared::argument_nodes(node)
                .first()
                .copied()
                .unwrap_or(node)
                .start_byte(),
        );
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(VariableName, "cops/rspec/variable_name");
}
