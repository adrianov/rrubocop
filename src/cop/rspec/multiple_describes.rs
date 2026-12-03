//! RSpec/MultipleDescribes — multiple top-level example groups.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, is_example_group, is_top_level_group, method_loc,
    program_ancestor, top_level_groups,
};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MultipleDescribes;

const MSG: &str = "Do not use multiple top-level example groups - try to nest them.";

fn top_example_groups<'a>(source: &'a SourceFile, prog: Node<'a>) -> Vec<Node<'a>> {
    top_level_groups(source, prog)
        .into_iter()
        .filter(|g| bare_rspec_call(source, *g).is_some_and(is_example_group))
        .collect()
}

fn report_extra_top_level(
    source: &SourceFile,
    cop: &MultipleDescribes,
    node: Node<'_>,
    groups: &[Node<'_>],
    diagnostics: &mut Vec<Diagnostic>,
) {
    if groups.len() <= 1 || groups[0].id() == node.id() {
        return;
    }
    let (line, col) = method_loc(source, node);
    diagnostics.push(cop.diagnostic(source, line, col, MSG.into()));
}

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
        let Some(prog) = program_ancestor(node) else {
            return;
        };
        report_extra_top_level(source, self, node, &top_example_groups(source, prog), diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MultipleDescribes, "cops/rspec/multiple_describes");
}