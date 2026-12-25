//! Gemspec/RequiredRubyVersion — `required_ruby_version` must be present and
//! match `TargetRubyVersion` from the config.

use tree_sitter::{Node, Tree};

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, for_each_descendant, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::codemap::CodeMap;
use crate::parse::source::SourceFile;

const NOT_EQUAL_MSG: &str = "`required_ruby_version` and `TargetRubyVersion` ({}, which may be specified in .rubocop.yml) should be equal.";
const MISSING_MSG: &str = "`required_ruby_version` should be specified.";

pub struct RequiredRubyVersion;

impl Cop for RequiredRubyVersion {
    fn name(&self) -> &'static str {
        "Gemspec/RequiredRubyVersion"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/*.gemspec"]
    }

    fn uses_source_phase(&self) -> bool {
        true
    }

    fn check_source(
        &self,
        source: &SourceFile,
        tree: &Tree,
        _code_map: &CodeMap,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let target = config.get_f64("TargetRubyVersion", 2.7);
        let mut found = false;
        for_each_descendant(tree.root_node(), |node| {
            if let Some(arg) = version_assignment(source, node) {
                found = true;
                self.check_assignment(source, arg, target, diagnostics);
            }
        });
        if !found {
            diagnostics.push(self.diagnostic(source, 1, 0, MISSING_MSG.to_string()));
        }
    }
}

impl RequiredRubyVersion {
    fn check_assignment(
        &self,
        source: &SourceFile,
        arg: Node<'_>,
        target: f64,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if dynamic_version(arg) {
            return;
        }
        if extract_ruby_version(source, arg).as_deref() != Some(target_str(target).as_str()) {
            let (line, col) = source.offset_to_line_col(arg.start_byte());
            let mut diag =
                self.diagnostic(source, line, col, NOT_EQUAL_MSG.replace("{}", &target_str(target)));
            diag.highlight_length = highlight_len(source, arg.start_byte(), arg.end_byte());
            diagnostics.push(diag);
        }
    }
}

/// Left-hand side of `required_ruby_version = <arg>` → the argument.
fn version_assignment<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() != "assignment" {
        return None;
    }
    let left = node.child_by_field_name("left")?;
    let name = call_method_name(source, left)
        .map(|n| n.strip_suffix(b"=").unwrap_or(n));
    if left.kind() != "call" || name != Some(&b"required_ruby_version"[..]) {
        return None;
    }
    node.child_by_field_name("right")
}

/// RuboCop's `dynamic_version?`: receiver-less sends, variables, or any such
/// descendants make the version undecidable.
fn dynamic_version(node: Node<'_>) -> bool {
    let mut found = false;
    for_each_descendant(node, |n| found |= is_dynamic_kind(n));
    found
}

/// Bare variables and receiver-less calls make the version undecidable.
/// `Gem::Requirement.new(...)` constants live in a scope_resolution or
/// as a call receiver and are skipped.
fn is_dynamic_kind(node: Node<'_>) -> bool {
    let is_const = node.kind() == "constant"
        && node
            .parent()
            .is_some_and(|p| !matches!(p.kind(), "scope_resolution" | "call"));
    let is_variable = matches!(
        node.kind(),
        "identifier" | "self" | "instance_variable" | "class_variable" | "global_variable"
    );
    (is_variable || is_const)
        || (matches!(node.kind(), "call" | "command" | "command_call")
        && call_receiver(node).is_none()
        && node.parent().is_some_and(|p| p.kind() != "argument_list"))
}

/// `">= 2.5.0"` → `"2.5"`; picks the `>=`-ish string from array/Requirement forms.
fn extract_ruby_version(source: &SourceFile, arg: Node<'_>) -> Option<String> {
    let strings = version_strings(source, arg)?;
    let best = strings.iter().find(|s| s.contains(">=") || s.contains('>'))?;
    Some(version_digits(best))
}

fn version_strings(source: &SourceFile, arg: Node<'_>) -> Option<Vec<String>> {
    match arg.kind() {
        "string" => Some(vec![plain_string(source, arg)?]),
        "array" => Some(node_text_strings(source, version_array(arg))),
        "call" if call_method_name(source, arg) == Some(b"new") => {
            let strings: Vec<Node<'_>> = argument_nodes(arg)
                .into_iter()
                .filter(|a| a.kind() == "string")
                .collect();
            Some(node_text_strings(source, strings))
        }
        _ => None,
    }
}

fn node_text_strings(source: &SourceFile, nodes: Vec<Node<'_>>) -> Vec<String> {
    nodes
        .into_iter()
        .map(|s| String::from_utf8_lossy(node_bytes(source, s)).into_owned())
        .collect()
}

fn version_array(arg: Node<'_>) -> Vec<Node<'_>> {
    arg.named_children(&mut arg.walk())
        .filter(|c| c.kind() == "string")
        .collect()
}

/// First two digits of the version, joined with a dot (`">= 2.5.0"` → `"2.5"`).
fn version_digits(s: &str) -> String {
    let digits: Vec<char> = s.chars().filter(|c| c.is_ascii_digit()).take(2).collect();
    match digits.as_slice() {
        [a, b] => format!("{a}.{b}"),
        [a] => a.to_string(),
        _ => String::new(),
    }
}

fn plain_string(source: &SourceFile, string_node: Node<'_>) -> Option<String> {
    let content = string_node
        .children(&mut string_node.walk())
        .find(|c| c.kind() == "string_content")?;
    Some(String::from_utf8_lossy(node_bytes(source, content)).into_owned())
}

/// `2.7` → `"2.7"`, `3.0` → `"3.0"` (RuboCop renders `Float#to_s`-style).
fn target_str(v: f64) -> String {
    if (v * 10.0).round() % 10.0 == 0.0 {
        format!("{v:.1}")
    } else {
        v.to_string()
    }
}

fn highlight_len(source: &SourceFile, start: usize, end: usize) -> usize {
    let bytes = &source.as_bytes()[start..end];
    String::from_utf8_lossy(bytes.split(|&b| b == b'\n').next().unwrap_or(bytes))
        .chars()
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{assert_cop_no_offenses_full, assert_cop_no_offenses_full_with_config};

    #[test]
    fn missing_version_flagged() {
        let src = b"# rrubocop-filename: example.gemspec\nGem::Specification.new do |spec|\n  spec.name = 'x'\nend\n";
        let diags = crate::testutil::run_cop_full_internal(
            &RequiredRubyVersion,
            src,
            CopConfig::default(),
            "example.gemspec",
        );
        assert_eq!(diags.len(), 1, "{diags:?}");
        assert_eq!(diags[0].location.line, 1);
        assert_eq!(diags[0].location.column, 0);
        assert_eq!(diags[0].message, MISSING_MSG);
    }

    #[test]
    fn requirement_new_matches_target() {
        let src = b"# rrubocop-filename: example.gemspec\nGem::Specification.new do |spec|\n  spec.required_ruby_version = Gem::Requirement.new('>= 2.7')\nend\n";
        assert_cop_no_offenses_full(&RequiredRubyVersion, src);
    }

    #[test]
    fn target_3_0_config_mismatch() {
        let src = b"# rrubocop-filename: example.gemspec\nGem::Specification.new do |spec|\n  spec.required_ruby_version = '>= 2.7'\nend\n";
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("TargetRubyVersion".into(), serde_yml::Value::from(3.0));
        let diags = crate::testutil::run_cop_full_internal(
            &RequiredRubyVersion,
            src,
            cfg,
            "example.gemspec",
        );
        assert_eq!(diags.len(), 1, "{diags:?}");
        assert!(
            diags[0]
                .message
                .contains("(3.0, which may be specified in .rubocop.yml)"),
            "{diags:?}"
        );
    }

    #[test]
    fn dynamic_versions_skipped() {
        let src = b"# rrubocop-filename: example.gemspec\nmin = '>= 2.4'\nGem::Specification.new do |spec|\n  spec.required_ruby_version = min\nend\n";
        assert_cop_no_offenses_full(&RequiredRubyVersion, src);
    }

    #[test]
    fn array_form_matching_target_clean() {
        assert_cop_no_offenses_full_with_config(
            &RequiredRubyVersion,
            b"# rrubocop-filename: e.gemspec\nGem::Specification.new do |spec|\n  spec.required_ruby_version = ['>= 2.7.0', '< 3.0.0']\nend\n",
            CopConfig::default(),
        );
    }

    crate::cop_fixture_tests!(RequiredRubyVersion, "cops/gemspec/required_ruby_version");
}
