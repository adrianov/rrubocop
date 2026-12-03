//! Offense location + message for boolean-literal branches.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

use super::cond;

pub(super) fn offense(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<(usize, String)> {
    if node.kind() == "conditional" {
        ternary_offense(source, node, config)
    } else {
        if_unless_offense(source, node, config)
    }
}

fn if_unless_offense(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<(usize, String)> {
    if cond::has_elsif(node) || !cond::bool_branches(node) {
        return None;
    }
    if !cond::return_boolean_value(source, cond::condition(node)?, config) {
        return None;
    }
    let kw = cond::keyword_node(source, node).unwrap_or(node);
    let word = std::str::from_utf8(node_bytes(source, kw)).unwrap_or("if");
    Some((
        kw.start_byte(),
        format!("Remove redundant `{word}` with boolean literal branches."),
    ))
}

fn ternary_offense(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<(usize, String)> {
    let (cond_n, then_n, else_n) = cond::ternary_parts(node)?;
    if !cond::bool_pair(then_n, else_n) {
        return None;
    }
    if !cond::return_boolean_value(source, cond_n, config) {
        return None;
    }
    Some((
        cond::qmark(node)?.start_byte(),
        "Remove redundant ternary operator with boolean literal branches.".to_string(),
    ))
}
