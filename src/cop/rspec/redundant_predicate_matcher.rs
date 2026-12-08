//! RSpec/RedundantPredicateMatcher — prefer `include` over `be_include`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, method_span};
use crate::cop::shared::{argument_nodes, call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantPredicateMatcher;

/// RuboCop `RESTRICT_ON_SEND` — only these `be_*` forms have a bare matcher.
const REDUNDANT: &[&[u8]] = &[
    b"be_all",
    b"be_cover",
    b"be_end_with",
    b"be_eql",
    b"be_equal",
    b"be_exist",
    b"be_exists",
    b"be_include",
    b"be_match",
    b"be_respond_to",
    b"be_start_with",
];

fn preferred(method: &[u8]) -> Option<&'static str> {
    match method {
        b"be_all" => Some("all"),
        b"be_cover" => Some("cover"),
        b"be_end_with" => Some("end_with"),
        b"be_eql" => Some("eql"),
        b"be_equal" => Some("equal"),
        b"be_exist" | b"be_exists" => Some("exist"),
        b"be_include" => Some("include"),
        b"be_match" => Some("match"),
        b"be_respond_to" => Some("respond_to"),
        b"be_start_with" => Some("start_with"),
        _ => None,
    }
}

fn parent_is_block(node: Node<'_>) -> bool {
    node.parent()
        .is_some_and(|p| matches!(p.kind(), "block" | "do_block"))
}

fn replaceable(source: &SourceFile, node: Node<'_>) -> bool {
    if call_method_name(source, node) != Some(b"be_all") {
        return true;
    }
    argument_nodes(node)
        .first()
        .is_some_and(|a| matches!(a.kind(), "call" | "command" | "identifier"))
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(&'a [u8], &'static str)> {
    let method = call_method_name(source, node)?;
    if !REDUNDANT.contains(&method) {
        return None;
    }
    if argument_nodes(node).is_empty() || parent_is_block(node) {
        return None;
    }
    if !replaceable(source, node) {
        return None;
    }
    Some((method, preferred(method)?))
}

impl Cop for RedundantPredicateMatcher {
    fn name(&self) -> &'static str {
        "RSpec/RedundantPredicateMatcher"
    }
    fn supports_autocorrect(&self) -> bool {
        true
    }
    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }
    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }
    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        REDUNDANT
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((method, pref)) = offense(source, node) else {
            return;
        };
        let (start, end) = method_span(node);
        let (line, col) = source.offset_to_line_col(start);
        let original = std::str::from_utf8(method).unwrap_or("be_");
        let mut diag = self.diagnostic(
            source,
            line,
            col,
            format!("Use `{pref}` instead of `{original}`."),
        );
        // RuboCop does not autocorrect `be_all` (becomes `all be(...)`).
        let can_fix = method != b"be_all"
            && push_replace(&mut corrections, start, end, pref, self.name());
        if can_fix {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantPredicateMatcher, "cops/rspec/redundant_predicate_matcher");
}
