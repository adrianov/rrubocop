//! Performance/RegexpMatch — prefer `match?` when `MatchData` is unused.

mod last_match;
mod matcher;

use tree_sitter::Node;

use crate::cop::shared::{named_kids, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use last_match::{last_match_used, program_root, scope_body, scope_root};
use matcher::is_match_expr;

pub struct RegexpMatch;

/// `(current form, negated)` when the condition can use `match?`.
fn flagged(source: &SourceFile, cond: Node<'_>, config: &CopConfig) -> Option<(&'static str, bool)> {
    (config.get_f64("TargetRubyVersion", 3.4) >= 2.4).then_some(())?;
    let found = is_match_expr(source, cond)?;
    let scope = scope_root(cond);
    let body = scope.and_then(scope_body).unwrap_or_else(|| program_root(cond));
    (!last_match_used(source, cond, body, scope)).then_some(found)
}

fn check_condition(
    cop: &RegexpMatch,
    source: &SourceFile,
    cond: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some((current, neg)) = flagged(source, cond, config) else {
        return;
    };
    let negation = if neg { "!" } else { "" };
    let msg = format!("Use `{negation}match?` instead of `{current}` when `MatchData` is not used.");
    let (line, col) = source.offset_to_line_col(cond.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg);
    if current == "match" {
        if let Some(meth) = cond
            .child_by_field_name("method")
            .or_else(|| cond.child_by_field_name("name"))
        {
            diag.corrected =
                push_replace(corrections, meth.start_byte(), meth.end_byte(), "match?", cop.name());
        }
    }
    diagnostics.push(diag);
}

fn when_condition(when: Node<'_>) -> Option<Node<'_>> {
    named_kids(when)
        .into_iter()
        .find(|c| !matches!(c.kind(), "then" | "comment"))
}

fn plain_case(node: Node<'_>) -> bool {
    node.kind() == "case" && node.child_by_field_name("condition").is_none()
}

fn when_conditions(case: Node<'_>) -> Vec<Node<'_>> {
    named_kids(case)
        .into_iter()
        .filter(|c| c.kind() == "when")
        .filter_map(when_condition)
        .collect()
}

/// Conditions to check: `if` / `unless` conditions and subject-less `case` / `when`.
fn conditions(node: Node<'_>) -> Vec<Node<'_>> {
    match node.kind() {
        "if" | "unless" => node.child_by_field_name("condition").into_iter().collect(),
        "case" if plain_case(node) => when_conditions(node),
        "when" if node.parent().is_some_and(plain_case) => when_condition(node).into_iter().collect(),
        _ => Vec::new(),
    }
}

impl Cop for RegexpMatch {
    fn name(&self) -> &'static str {
        "Performance/RegexpMatch"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "unless", "case", "when"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        for cond in conditions(node) {
            check_condition(self, source, cond, config, diagnostics, &mut corrections);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RegexpMatch, "cops/performance/regexp_match");
}
