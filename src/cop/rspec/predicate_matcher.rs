//! RSpec/PredicateMatcher — inflected / explicit predicate expectations.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, is_runner};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct PredicateMatcher;

fn runner_matcher<'a>(source: &'a SourceFile, runner: Node<'a>) -> Option<Node<'a>> {
    if let Some(m) = argument_nodes(runner).into_iter().next() {
        return Some(m);
    }
    let mut cur = runner.walk();
    runner.named_children(&mut cur).find(|child| {
        if child.kind() == "identifier" {
            let name = node_bytes(source, *child);
            return !matches!(name, b"to" | b"not_to" | b"to_not");
        }
        matches!(child.kind(), "call" | "command")
    })
}

fn boolean_matcher(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() == "identifier" {
        return matches!(
            node_bytes(source, node),
            b"be_truthy"
                | b"be_falsey"
                | b"be_falsy"
                | b"a_truthy_value"
                | b"a_falsey_value"
                | b"a_falsy_value"
        );
    }
    let Some(method) = call_method_name(source, node) else {
        return false;
    };
    if matches!(
        method,
        b"be_truthy"
            | b"be_falsey"
            | b"be_falsy"
            | b"a_truthy_value"
            | b"a_falsey_value"
            | b"a_falsy_value"
    ) {
        return true;
    }
    matches!(method, b"be" | b"eq" | b"eql" | b"equal")
        && argument_nodes(node)
            .first()
            .is_some_and(|a| matches!(a.kind(), "true" | "false"))
}

fn predicate_method<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let method = call_method_name(source, node)?;
    if !method.ends_with(b"?") {
        return None;
    }
    if method == b"respond_to?" && argument_nodes(node).len() > 1 {
        return None;
    }
    Some(method)
}

fn inflected_matcher(name: &str) -> String {
    match name {
        "is_a?" => "be_a".into(),
        "instance_of?" => "be_an_instance_of".into(),
        "include?" | "respond_to?" => name.trim_end_matches('?').into(),
        "exist?" | "exists?" => "exist".into(),
        _ if name.starts_with("has_") => name
            .strip_suffix('?')
            .unwrap_or(name)
            .replacen("has_", "have_", 1),
        _ => format!("be_{}", name.strip_suffix('?').unwrap_or(name)),
    }
}

fn expect_actual<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if !is_runner(call_method_name(source, node).unwrap_or(b"")) {
        return None;
    }
    let expect = call_receiver(node)?;
    if call_method_name(source, expect) != Some(b"expect") {
        return None;
    }
    let actual = argument_nodes(expect).into_iter().next()?;
    Some((expect, actual))
}

fn inflected_message(pred: &[u8]) -> String {
    let pred_str = std::str::from_utf8(pred).unwrap_or("foo?");
    let matcher_name = inflected_matcher(pred_str);
    format!("Prefer using `{matcher_name}` matcher over `{pred_str}`.")
}

fn inflected_offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, String)> {
    let (_, actual) = expect_actual(source, node)?;
    let pred = predicate_method(source, actual)?;
    let matcher = runner_matcher(source, node)?;
    if !boolean_matcher(source, matcher) {
        return None;
    }
    Some((method_node(actual).unwrap_or(actual), inflected_message(pred)))
}

impl Cop for PredicateMatcher {
    fn name(&self) -> &'static str {
        "RSpec/PredicateMatcher"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to", b"not_to", b"to_not"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if config.get_str("EnforcedStyle", "inflected") != "inflected" {
            return;
        }
        let Some((at, msg)) = inflected_offense(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(at.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, msg));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(PredicateMatcher, "cops/rspec/predicate_matcher");
}
