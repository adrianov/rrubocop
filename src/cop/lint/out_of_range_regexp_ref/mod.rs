//! Lint/OutOfRangeRegexpRef — `$N` beyond the regexp capture count.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/out_of_range_regexp_ref.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::codemap::CodeMap;
use crate::parse::source::SourceFile;

mod scan;
mod walk;

use walk::{walk, State};

/// Lint/OutOfRangeRegexpRef.
pub struct OutOfRangeRegexpRef;

/// Regexp conditions of a `when` clause, document order.
fn when_regexp_conditions(node: Node<'_>) -> Vec<Node<'_>> {
    let mut out = Vec::new();
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        match child.kind() {
            "regex" => out.push(child),
            "pattern" => {
                let mut pc = child.walk();
                for inner in child.named_children(&mut pc) {
                    if inner.kind() == "regex" {
                        out.push(inner);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Regexp patterns of an `in_clause`: all regexp descendants of the named
/// children before the `then` body.
fn in_pattern_regexps(node: Node<'_>) -> Vec<Node<'_>> {
    let mut out = Vec::new();
    let mut cur = node.walk();
    let kids: Vec<Node<'_>> = node.children(&mut cur).collect();
    for child in kids {
        if child.is_named() && child.kind() != "then" {
            collect_regex_descendants(child, &mut out);
        }
    }
    out
}

fn collect_regex_descendants<'a>(node: Node<'a>, out: &mut Vec<Node<'a>>) {
    if node.kind() == "regex" {
        out.push(node);
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        collect_regex_descendants(child, out);
    }
}

impl Cop for OutOfRangeRegexpRef {
    fn name(&self) -> &'static str {
        "Lint/OutOfRangeRegexpRef"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        false
    }

    fn safe_autocorrect(&self) -> bool {
        false // Safe: false
    }

    fn uses_source_phase(&self) -> bool {
        true
    }

    fn check_source(
        &self,
        source: &SourceFile,
        tree: &tree_sitter::Tree,
        _code_map: &CodeMap,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let mut state = State {
            valid_ref: Some(0),
        };
        let cop = OutOfRangeRegexpRef;
        walk(
            &cop,
            &mut state,
            source,
            tree.root_node(),
            diagnostics,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(OutOfRangeRegexpRef, "cops/lint/out_of_range_regexp_ref");
}

