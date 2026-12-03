//! RSpec/MultipleDescribes — multiple top-level example groups.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, is_example_group, is_top_level_group, top_level_groups,
};
use crate::cop::shared::method_node;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MultipleDescribes;

const MSG: &str = "Do not use multiple top-level example groups - try to nest them.";

impl Cop for MultipleDescribes {
    fn name(&self) -> &'static str {
        "RSpec/MultipleDescribes"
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
        let Some(method) = bare_rspec_call(source, node) else {
            return;
        };
        if !is_example_group(method) || !is_top_level_group(source, node) {
            return;
        }
        let mut p = node.parent();
        let prog = loop {
            match p {
                Some(n) if n.kind() == "program" => break Some(n),
                Some(n) => p = n.parent(),
                None => break None,
            }
        };
        let Some(prog) = prog else {
            return;
        };
        let groups: Vec<_> = top_level_groups(source, prog)
            .into_iter()
            .filter(|g| bare_rspec_call(source, *g).is_some_and(is_example_group))
            .collect();
        // Report on subsequent top-level groups (RuboCop marks the duplicates, not the first).
        if groups.len() <= 1 || groups[0].id() == node.id() {
            return;
        }
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MultipleDescribes, "cops/rspec/multiple_describes");
}
