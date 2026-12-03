//! RSpec/NestedGroups — limit example-group nesting.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, is_example_group};
use crate::cop::shared::method_node;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct NestedGroups;

fn nesting_depth(source: &SourceFile, node: Node<'_>) -> usize {
    let mut depth = 0;
    let mut p = node.parent();
    while let Some(cur) = p {
        if matches!(cur.kind(), "do_block" | "block") {
            if cur.parent().is_some_and(|call| {
                bare_rspec_call(source, call).is_some_and(is_example_group)
            }) {
                depth += 1;
            }
        }
        p = cur.parent();
    }
    depth
}

impl Cop for NestedGroups {
    fn name(&self) -> &'static str { "RSpec/NestedGroups" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !bare_rspec_call(source, node).is_some_and(is_example_group) { return; }
        let max = config.get_usize("Max", 3);
        let depth = nesting_depth(source, node) + 1; // include self
        if depth <= max { return; }
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        diagnostics.push(self.diagnostic(
            source, line, col,
            format!("Maximum example group nesting exceeded [{depth}/{max}]."),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NestedGroups, "cops/rspec/nested_groups");
}
