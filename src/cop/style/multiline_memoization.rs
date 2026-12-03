//! Style/MultilineMemoization — wrap multiline `||=` RHS.
//!
//! Implements default `EnforcedStyle: keyword` (parens → `begin`/`end`).
//! `braces` style is not enforced here.

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MultilineMemoization;

const KEYWORD_MSG: &str = "Wrap multiline memoization blocks in `begin` and `end`.";

// Keep stub export live; heuristics/stubs.rs is owned by other agents.
const _: fn(&SourceFile, Node<'_>, &CopConfig) -> bool =
    crate::cop::style::heuristics::matches_multiline_memoization;

impl Cop for MultilineMemoization {
    fn name(&self) -> &'static str {
        "Style/MultilineMemoization"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["operator_assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if config.get_str("EnforcedStyle", "keyword") != "keyword" {
            return;
        }
        let Some(rhs) = bad_paren_rhs(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, KEYWORD_MSG.to_string());
        if correct_to_begin(rhs, &mut corrections, self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

fn bad_paren_rhs<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if !is_or_asgn(source, node) {
        return None;
    }
    let rhs = node.child_by_field_name("right").or_else(|| {
        let mut cur = node.walk();
        node.named_children(&mut cur).nth(1)
    })?;
    if rhs.kind() != "parenthesized_statements" {
        return None;
    }
    (rhs.start_position().row != rhs.end_position().row).then_some(rhs)
}

fn is_or_asgn(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| !c.is_named() && source.as_bytes().get(c.start_byte()..c.end_byte()) == Some(b"||="))
}

fn correct_to_begin(
    rhs: Node<'_>,
    corrections: &mut Option<&mut Vec<Correction>>,
    cop: &'static str,
) -> bool {
    let Some((open, close)) = paren_pair(rhs) else {
        return false;
    };
    push_replace(corrections, open.start_byte(), open.end_byte(), "begin", cop)
        && push_replace(corrections, close.start_byte(), close.end_byte(), "end", cop)
}

fn paren_pair(rhs: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    let mut cur = rhs.walk();
    let kids: Vec<_> = rhs.children(&mut cur).collect();
    let open = *kids.iter().find(|c| c.kind() == "(")?;
    let close = *kids.iter().rev().find(|c| c.kind() == ")")?;
    Some((open, close))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MultilineMemoization, "cops/style/multiline_memoization");
}
