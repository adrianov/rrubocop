//! Style/HashLikeCase — uniform `case`/`when` mapping → hash lookup.

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct HashLikeCase;

fn condition_kind(node: Node<'_>) -> bool {
    matches!(node.kind(), "string" | "simple_symbol")
}

fn named_kids_of(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).collect()
}

/// Reference `recursive_basic_literal?` (compact): literals and arrays/hashes of them.
fn recursive_basic(node: Node<'_>) -> bool {
    match node.kind() {
        "integer" | "float" | "rational" | "complex" | "simple_symbol" | "symbol" | "true"
        | "false" | "nil" | "string" => true,
        "array" | "symbol_array" | "string_array" | "hash" => named_kids_of(node)
            .iter()
            .filter(|c| c.kind() != "comment")
            .all(|c| recursive_basic(*c)),
        _ => false,
    }
}

/// A `when` branch qualifies when it has one str/sym pattern and a single
/// recursive-basic-literal body statement.
///
/// Grammar: `when` holds `pattern`-field children plus a named `then`
/// (`body` field) wrapping the branch statements.
/// Single str/sym pattern of the `when`, if it has exactly one.
fn single_pattern<'a>(when: Node<'a>) -> Option<Node<'a>> {
    let mut cur = when.walk();
    // The `pattern` field holds a wrapper node around the actual condition.
    let patterns: Vec<Node<'_>> = when
        .children_by_field_name("pattern", &mut cur)
        .flat_map(|p| named_kids_of(p))
        .collect();
    (patterns.len() == 1 && condition_kind(patterns[0])).then(|| patterns[0].clone())
}

fn uniform_when(when: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    let pattern = single_pattern(when)?;
    let then = when.child_by_field_name("body")?;
    let statements = named_kids_of(then);
    (statements.len() == 1 && recursive_basic(statements[0])).then(|| (pattern, statements[0]))
}

impl Cop for HashLikeCase {
    fn name(&self) -> &'static str {
        "Style/HashLikeCase"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["case"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        // Reference pattern requires a `case` subject.
        if node.child_by_field_name("value").is_none() {
            return;
        }
        let min = config.get_usize("MinBranchesCount", 3);
        let (whens, has_else) = collect_whens(node);
        if has_else || whens.len() < min {
            return;
        }
        let Some((conditions, bodies)) = uniform_branches(&whens) else {
            return;
        };
        if same_kinds(&conditions) && same_kinds(&bodies) {
            report(self, source, node, diagnostics);
        }
    }
}

/// (when children, whether an else branch exists).
fn collect_whens(node: Node<'_>) -> (Vec<Node<'_>>, bool) {
    let mut whens = Vec::new();
    let mut has_else = false;
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        match child.kind() {
            "when" => whens.push(child),
            "else" => has_else = true,
            _ => {}
        }
    }
    (whens, has_else)
}

/// Every when must have a uniform (condition, body); otherwise None.
fn uniform_branches<'a>(whens: &[Node<'a>]) -> Option<(Vec<Node<'a>>, Vec<Node<'a>>)> {
    let mut conditions = Vec::new();
    let mut bodies = Vec::new();
    for when in whens {
        let (condition, body) = uniform_when(*when)?;
        conditions.push(condition);
        bodies.push(body);
    }
    Some((conditions, bodies))
}

fn same_kinds(nodes: &[Node<'_>]) -> bool {
    nodes.iter().all(|n| n.kind() == nodes[0].kind())
}

/// Diagnostic suggesting a hash lookup for the uniform case-when.
fn report(
    cop: &HashLikeCase,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    diagnostics.push(cop.diagnostic(
        source,
        line,
        col,
        "Consider replacing `case-when` with a hash lookup.".to_string(),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HashLikeCase, "cops/style/hash_like_case");

    #[test]
    fn min_branches_count_three_branches_quiet_at_four() {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("MinBranchesCount".into(), serde_yml::Value::from(4));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &HashLikeCase,
            b"case country\nwhen 'europe'\n  'eu'\nwhen 'america'\n  'us'\nwhen 'australia'\n  'au'\nend\n",
            cfg,
        );
    }
}
