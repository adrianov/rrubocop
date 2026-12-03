//! RSpec/RedundantPredicateMatcher — prefer `include` over `be_include`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, method_span};
use crate::cop::shared::{call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantPredicateMatcher;

fn preferred(method: &[u8]) -> Option<String> {
    let s = std::str::from_utf8(method).ok()?;
    let rest = s.strip_prefix("be_")?;
    let name = if rest == "exists" { "exist" } else { rest };
    Some(name.into())
}

fn boolean_matcher(method: &[u8]) -> bool {
    matches!(method, b"be_truthy" | b"be_falsey" | b"be_falsy" | b"be_nil")
}

fn redundant_pref<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(&'a [u8], String)> {
    let method = call_method_name(source, node)?;
    if !method.starts_with(b"be_") || boolean_matcher(method) {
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

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((method, pref)) = redundant_pref(source, node) else {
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
        if push_replace(&mut corrections, start, end, &pref, self.name()) {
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
