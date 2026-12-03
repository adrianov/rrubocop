//! RSpec/ImplicitExpect — `should` vs `is_expected`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{
    call_method_name, call_receiver, method_node, node_text, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ImplicitExpect;

fn replacement(style: &str, found: &str) -> Option<&'static str> {
    let prefer = if style == "is_expected" {
        "is_expected"
    } else {
        "should"
    };
    if found == prefer || found.starts_with(&format!("{prefer}.")) {
        return None;
    }
    match (style, found) {
        ("is_expected", "should") => Some("is_expected.to"),
        ("is_expected", "should_not") => Some("is_expected.not_to"),
        ("should", "is_expected.to" | "is_expected") => Some("should"),
        ("should", "is_expected.not_to" | "is_expected.to_not") => Some("should_not"),
        _ => None,
    }
}

fn should_call<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    if call_receiver(node).is_some() {
        return None;
    }
    let name = call_method_name(source, node)?;
    matches!(name, b"should" | b"should_not").then_some(name)
}

fn offense_span(source: &SourceFile, node: Node<'_>) -> Option<(String, usize, usize)> {
    if let Some(name) = should_call(source, node) {
        let bad = std::str::from_utf8(name).unwrap_or("should");
        let meth = method_node(node).unwrap_or(node);
        return Some((bad.to_string(), meth.start_byte(), meth.end_byte()));
    }
    let found = is_expected_runner(source, node)?;
    let recv = call_receiver(node)?;
    Some((found, recv.start_byte(), node.end_byte()))
}

fn is_expected_runner(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let recv = call_receiver(node)?;
    if call_method_name(source, recv) != Some(b"is_expected") {
        return None;
    }
    let run = call_method_name(source, node)?;
    if !matches!(run, b"to" | b"not_to" | b"to_not") {
        return None;
    }
    let run_text = std::str::from_utf8(run).unwrap_or("to");
    Some(format!("{}.{run_text}", node_text(source, recv)))
}

fn report(
    cop: &ImplicitExpect,
    source: &SourceFile,
    start: usize,
    end: usize,
    bad: &str,
    good: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, format!("Prefer `{good}` over `{bad}`."));
    if push_replace(corrections, start, end, good, cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for ImplicitExpect {
    fn name(&self) -> &'static str {
        "RSpec/ImplicitExpect"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((bad, start, end)) = offense_span(source, node) else {
            return;
        };
        let Some(good) = replacement(config.get_str("EnforcedStyle", "is_expected"), &bad) else {
            return;
        };
        report(self, source, start, end, &bad, good, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ImplicitExpect, "cops/rspec/implicit_expect");
}