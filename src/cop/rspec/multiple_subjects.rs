//! RSpec/MultipleSubjects — at most one subject per group.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, is_group, is_subject_helper,
};
use crate::cop::shared::method_node;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MultipleSubjects;
const MSG: &str = "Do not set more than one subject per example group.";

fn group_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements") {
        let mut cur = body.walk();
        body.named_children(&mut cur).filter(|c| c.kind() != "comment").collect()
    } else {
        vec![body]
    }
}

fn is_subject(source: &SourceFile, stmt: Node<'_>) -> bool {
    matches!(stmt.kind(), "call" | "command")
        && bare_rspec_call(source, stmt).is_some_and(is_subject_helper)
}

impl Cop for MultipleSubjects {
    fn name(&self) -> &'static str { "RSpec/MultipleSubjects" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !bare_rspec_call(source, node).is_some_and(is_group) { return; }
        let Some(body) = call_block(node).and_then(block_body) else { return; };
        let subjects: Vec<_> = group_stmts(body).into_iter().filter(|s| is_subject(source, *s)).collect();
        if subjects.len() < 2 { return; }
        // RuboCop flags the first subject when multiples exist
        let meth = method_node(subjects[0]).unwrap_or(subjects[0]);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MultipleSubjects, "cops/rspec/multiple_subjects");
}
