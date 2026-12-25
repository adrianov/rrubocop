//! Lint/DuplicateBranch — repeated bodies within if/unless, case, case-in
//! and rescue constructs.

mod branches;
mod literals;

use std::collections::HashSet;

use literals::{is_const_branch, literal_branch, unwrap_clause};
use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct DuplicateBranch;

const MSG: &str = "Duplicate branch body detected.";

use branches::{body_text, offense_range, Branch};

/// Branch position: a `then`-style body or an `else` clause body.
fn push_elsif_branches<'a>(node: Node<'a>, branches: &mut Vec<Branch<'a>>) -> Option<Node<'a>> {
    match node.kind() {
        "elsif" => {
            if let Some(body) = node.child_by_field_name("consequence") {
                branches.push(Branch::Body(body));
            }
            node.child_by_field_name("alternative")
        }
        "else" => {
            branches.push(Branch::Else(node));
            None
        }
        _ => None,
    }
}

fn if_unless_branches<'a>(node: Node<'a>) -> Vec<Branch<'a>> {
    let mut branches = Vec::new();
    let mut cur = node.child_by_field_name("alternative");
    while let Some(n) = cur {
        cur = push_elsif_branches(n, &mut branches);
    }
    if let Some(then) = node.child_by_field_name("consequence") {
        if node.kind() == "unless" {
            // RuboCop normalizes `unless` to [else_body, then_body].
            branches.push(Branch::Body(then));
        } else {
            branches.insert(0, Branch::Body(then));
        }
    }
    branches
}

fn clause_branches<'a>(
    node: Node<'a>,
    clause_kind: &str,
    body_field: &str,
) -> Vec<Branch<'a>> {
    let mut branches = Vec::new();
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        if child.kind() == clause_kind {
            if let Some(body) = child.child_by_field_name(body_field) {
                branches.push(Branch::Body(body));
            }
        } else if child.kind() == "else" {
            branches.push(Branch::Else(child));
        }
    }
    branches
}

fn collect_branches(node: Node<'_>) -> Vec<Branch<'_>> {
    match node.kind() {
        "conditional" => ["consequence", "alternative"]
            .iter()
            .filter_map(|f| node.child_by_field_name(f))
            .map(Branch::Body)
            .collect(),
        "if" | "unless" => if_unless_branches(node),
        "case" => clause_branches(node, "when", "body"),
        "case_match" => clause_branches(node, "in_clause", "body"),
        "begin" => clause_branches(node, "rescue", "body"),
        _ => Vec::new(),
    }
}

fn considered_branches<'a>(
    branches: Vec<Branch<'a>>,
    ignore_literal: bool,
    ignore_const: bool,
) -> Vec<Branch<'a>> {
    branches
        .into_iter()
        .filter(|branch| {
            let n = unwrap_clause(branch.node());
            !(ignore_literal && literal_branch(n, ignore_const))
                && !(ignore_const && is_const_branch(n))
        })
        .collect()
}

fn report_duplicate(
    cop: &DuplicateBranch,
    source: &SourceFile,
    branch: Branch<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (start, _) = offense_range(branch);
    let (line, col) = source.offset_to_line_col(start);
    diagnostics.push(cop.diagnostic(source, line, col, MSG.to_string()));
}

impl Cop for DuplicateBranch {
    fn name(&self) -> &'static str {
        "Lint/DuplicateBranch"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "unless", "conditional", "case", "case_match", "begin"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let ignore_literal = config.get_bool("IgnoreLiteralBranches", false);
        let ignore_const = config.get_bool("IgnoreConstantBranches", false);
        let ignore_dup_else = config.get_bool("IgnoreDuplicateElseBranch", false);
        let considered = considered_branches(
            collect_branches(node),
            ignore_literal,
            ignore_const,
        );
        let mut seen: HashSet<Vec<u8>> = HashSet::new();
        for (idx, branch) in considered.iter().enumerate() {
            if seen.insert(body_text(source, branch.node()).to_vec()) {
                continue;
            }
            if else_exemption(ignore_dup_else, &considered, idx, branch) {
                continue;
            }
            report_duplicate(self, source, *branch, diagnostics);
        }
    }
}

/// `IgnoreDuplicateElseBranch` spares only the last branch of a construct
/// with more than two branches.
fn else_exemption(
    ignore_dup_else: bool,
    considered: &[Branch<'_>],
    idx: usize,
    branch: &Branch<'_>,
) -> bool {
    ignore_dup_else
        && considered.len() > 2
        && idx + 1 == considered.len()
        && matches!(branch, Branch::Else(_))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DuplicateBranch, "cops/lint/duplicate_branch");

    fn cfg(opts: &[(&str, bool)]) -> CopConfig {
        let mut c = CopConfig::default();
        for (k, v) in opts {
            c.options.insert(k.to_string(), serde_yml::Value::Bool(*v));
        }
        c
    }

    #[test]
    fn literal_branches_ignored_when_configured() {
        let src = b"case size\nwhen \"small\" then 100\nwhen \"medium\" then 250\nwhen \"large\" then 1000\nelse\n^ Lint/DuplicateBranch: Duplicate branch body detected.\n  250\nend\n";
        crate::testutil::assert_cop_offenses_full_with_config(&DuplicateBranch, src, cfg(&[]));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &DuplicateBranch,
            src,
            cfg(&[("IgnoreLiteralBranches", true)]),
        );
    }

    #[test]
    fn constant_branches_ignored_when_configured() {
        let src = b"case size\nwhen SMALL then SMALL\nwhen MEDIUM then 2\nelse\n^ Lint/DuplicateBranch: Duplicate branch body detected.\n  SMALL\nend\n";
        crate::testutil::assert_cop_offenses_full_with_config(&DuplicateBranch, src, cfg(&[]));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &DuplicateBranch,
            src,
            cfg(&[("IgnoreConstantBranches", true)]),
        );
    }

    #[test]
    fn duplicate_else_ignored_when_configured() {
        let src = b"if foo\n  do_foo\nelsif bar\n  do_bar\nelse\n  do_foo\nend\n";
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &DuplicateBranch,
            src,
            cfg(&[("IgnoreDuplicateElseBranch", true)]),
        );
        // With only two branches the option does not apply.
        crate::testutil::assert_cop_offenses_full_with_config(
            &DuplicateBranch,
            b"if foo\n  do_foo\nelse\n^ Lint/DuplicateBranch: Duplicate branch body detected.\n  do_foo\nend\n",
            cfg(&[("IgnoreDuplicateElseBranch", true)]),
        );
    }
}
