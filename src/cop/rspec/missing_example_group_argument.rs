//! RSpec/MissingExampleGroupArgument — example groups need a first argument.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, call_block, is_group};
use crate::cop::shared::argument_nodes;
use crate::cop::rspec::helpers::method_loc;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MissingExampleGroupArgument;


impl Cop for MissingExampleGroupArgument {
    fn name(&self) -> &'static str {
        "RSpec/MissingExampleGroupArgument"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(name) = bare_rspec_call(source, node).filter(|n| is_group(n)) else {
            return;
        };
        if call_block(node).is_none() || !argument_nodes(node).is_empty() {
            return;
        }
        let (line, col) = method_loc(source, node);
        let label = std::str::from_utf8(name).unwrap_or("describe");
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            format!("The first argument to `{label}` should not be empty."),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        MissingExampleGroupArgument,
        "cops/rspec/missing_example_group_argument"
    );
}