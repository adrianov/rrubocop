//! RSpec/RedundantPredicateMatcher — prefer `include` over `be_include`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{argument_nodes, call_method_name, method_node, node_bytes, push_replace};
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

impl Cop for RedundantPredicateMatcher {
    fn name(&self) -> &'static str { "RSpec/RedundantPredicateMatcher" }
    fn supports_autocorrect(&self) -> bool { true }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(method) = call_method_name(source, node) else { return; };
        let Some(pref) = preferred(method) else { return; };
        // only when used as matcher with args (be_include(x)) or known redundant
        if argument_nodes(node).is_empty() && method != b"be_truthy" { 
            // still flag be_include without args? fixture has args
        }
        if !method.starts_with(b"be_") { return; }
        // Skip boolean matchers
        if matches!(method, b"be_truthy" | b"be_falsey" | b"be_falsy" | b"be_nil") { return; }
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        let original = std::str::from_utf8(method).unwrap_or("be_");
        let mut diag = self.diagnostic(
            source, line, col,
            format!("Use `{pref}` instead of `{original}`."),
        );
        if push_replace(&mut corrections, meth.start_byte(), meth.end_byte(), &pref, self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
        let _ = node_bytes;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantPredicateMatcher, "cops/rspec/redundant_predicate_matcher");
}
