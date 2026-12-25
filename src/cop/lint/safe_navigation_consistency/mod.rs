//! Lint/SafeNavigationConsistency — consistent `&.` usage across `&&`/`||` operands.

mod offenses;
mod parts;

use tree_sitter::Node;

use crate::cop::shared::{call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

use offenses::{already_appropriate, register_offense};
use parts::{find_consistent_parts, string_list};

/// Lint/SafeNavigationConsistency.
pub struct SafeNavigationConsistency;

const DEFAULT_ALLOWED_METHODS: &[&str] = &["present?", "blank?", "presence", "try", "try!"];

impl Cop for SafeNavigationConsistency {
    fn name(&self) -> &'static str {
        "Lint/SafeNavigationConsistency"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if operator(source, node).is_none() {
            return;
        }
        let nil_methods = nil_methods(config);
        for (_, group) in groups_by_receiver(source, &operands_of(source, node)) {
            report_group(self, source, &group, &nil_methods, diagnostics, &mut corrections);
        }
    }
}

/// `&&`/`||` operator token of a binary node, if present.
fn operator<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    node.children(&mut node.walk())
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
        .filter(|op| matches!(*op, b"&&" | b"||"))
}

/// Flatten `a && b || c` chains (parens unwrapped) into ordered call operands.
fn operands_of<'a>(source: &SourceFile, node: Node<'a>) -> Vec<Node<'a>> {
    let mut operands = Vec::new();
    collect_operands(source, node, &mut operands);
    operands
}

fn collect_operands<'a>(source: &SourceFile, node: Node<'a>, out: &mut Vec<Node<'a>>) {
    for side in [node.child_by_field_name("left"), node.child_by_field_name("right")] {
        let Some(side) = side.and_then(unwrap_parens) else {
            continue;
        };
        if side.kind() == "binary" && operator(source, side).is_some() {
            collect_operands(source, side, out);
        } else if side.kind() == "call" {
            out.push(side);
        }
    }
}

fn unwrap_parens(node: Node<'_>) -> Option<Node<'_>> {
    let mut side = node;
    while side.kind() == "parenthesized_statements" && side.named_child_count() == 1 {
        side = side.named_child(0)?;
    }
    Some(side)
}

/// Group operands sharing the same top-level receiver text.
fn groups_by_receiver<'a>(
    source: &SourceFile,
    operands: &[Node<'a>],
) -> Vec<(String, Vec<Node<'a>>)> {
    let mut groups: Vec<(String, Vec<Node<'_>>)> = Vec::new();
    for &operand in operands {
        match group_for(&mut groups, receiver_key(source, operand)) {
            Some(group) => group.push(operand),
            None => groups.push((receiver_key(source, operand), vec![operand])),
        }
    }
    groups
}

fn group_for<'a, 'b>(
    groups: &'a mut Vec<(String, Vec<Node<'b>>)>,
    key: String,
) -> Option<&'a mut Vec<Node<'b>>> {
    groups
        .iter_mut()
        .find_map(|(k, group)| (k == &key).then_some(group))
}

fn report_group(
    cop: &SafeNavigationConsistency,
    source: &SourceFile,
    group: &[Node<'_>],
    nil_methods: &[String],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some((dot_op, begin)) = find_consistent_parts(source, group, nil_methods) else {
        return;
    };
    for &operand in group.iter().skip(begin) {
        if already_appropriate(source, operand, dot_op) {
            continue;
        }
        register_offense(cop, source, operand, dot_op, diagnostics, corrections);
    }
}

fn receiver_key(source: &SourceFile, operand: Node<'_>) -> String {
    let mut top = operand;
    while top.parent().is_some_and(|p| p.kind() == "call") {
        top = top.parent().unwrap();
    }
    call_receiver(top)
        .map(|r| String::from_utf8_lossy(node_bytes(source, r)).into_owned())
        .unwrap_or_default()
}

fn nil_methods(config: &CopConfig) -> Vec<String> {
    string_list(config, "AllowedMethods", DEFAULT_ALLOWED_METHODS)
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SafeNavigationConsistency, "cops/lint/safe_navigation_consistency");

    #[test]
    fn no_offense_variants() {
        let src = b"\
foo&.bar && foo.baz
foo.bar && foo.baz
foo&.bar || foo&.baz
foo.bar && foo.other&.baz
foo.present? || foo&.name
";
        crate::testutil::assert_cop_no_offenses_full(&SafeNavigationConsistency, src);
    }
}
