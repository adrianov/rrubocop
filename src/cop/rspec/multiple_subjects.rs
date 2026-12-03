//! RSpec/MultipleSubjects — at most one subject per group.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, group_stmts, is_group,
    is_subject_helper, method_loc,
};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MultipleSubjects;
const MSG: &str = "Do not set more than one subject per example group.";

fn is_subject(source: &SourceFile, stmt: Node<'_>) -> bool {
    matches!(stmt.kind(), "call" | "command")
        && bare_rspec_call(source, stmt).is_some_and(is_subject_helper)
}

fn first_of_many_subjects<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if !bare_rspec_call(source, node).is_some_and(is_group) {
        return None;
    }
    let body = call_block(node).and_then(block_body)?;
    let subjects: Vec<_> = group_stmts(body)
        .into_iter()
        .filter(|s| is_subject(source, *s))
        .collect();
    (subjects.len() >= 2).then(|| subjects[0])
}

impl Cop for MultipleSubjects {
    fn name(&self) -> &'static str {
        "RSpec/MultipleSubjects"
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
        let Some(first) = first_of_many_subjects(source, node) else {
            return;
        };
        let (line, col) = method_loc(source, first);
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MultipleSubjects, "cops/rspec/multiple_subjects");
}
