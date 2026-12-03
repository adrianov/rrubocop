//! Performance/CompareWithBlock — `sort_by(&:foo)` instead of `sort { |a, b| a.foo <=> b.foo }`.

mod sides;

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, method_node, named_kids, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{Hit, block_of, emit_opt};
use sides::{left_side, side_key};

pub struct CompareWithBlock;

const REPLACEMENTS: &[(&[u8], &str)] = &[
    (b"sort", "sort_by"),
    (b"sort!", "sort_by!"),
    (b"min", "min_by"),
    (b"max", "max_by"),
    (b"minmax", "minmax_by"),
];

struct Compare {
    replacement: &'static str,
    vars: (String, String),
    method: String,
    key: Option<String>,
}

fn block_vars(source: &SourceFile, block: Node<'_>) -> Option<(String, String)> {
    let params = block.child_by_field_name("parameters")?;
    match named_kids(params).as_slice() {
        [a, b] if a.kind() == "identifier" && b.kind() == "identifier" => {
            Some((node_text(source, *a), node_text(source, *b)))
        }
        _ => None,
    }
}

fn block_body(block: Node<'_>) -> Option<Node<'_>> {
    let body = block.child_by_field_name("body")?;
    match named_kids(body).as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

/// `sort`-like call without arguments: the `_by` replacement.
fn replacement(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    let method = call_method_name(source, node)?;
    let found = REPLACEMENTS.iter().find(|(m, _)| *m == method)?;
    argument_nodes(node).is_empty().then_some(found.1)
}

fn compare(source: &SourceFile, node: Node<'_>) -> Option<Compare> {
    let replacement = replacement(source, node)?;
    let block = block_of(node)?;
    let vars = block_vars(source, block)?;
    let left = left_side(source, block_body(block)?, &vars)?;
    Some(Compare {
        replacement,
        vars,
        key: side_key(source, &left)?,
        method: left.method,
    })
}

impl Compare {
    fn instead(&self) -> String {
        match &self.key {
            Some(key) => format!(" {{ |a| a[{key}] }}"),
            None => format!("(&:{})", self.method),
        }
    }

    fn message(&self, current: &str) -> String {
        let (a, b) = &self.vars;
        format!(
            "Use `{}{}` instead of `{current} {{ |{a}, {b}| {} <=> {} }}`.",
            self.replacement,
            self.instead(),
            self.operand(a),
            self.operand(b)
        )
    }

    fn operand(&self, var: &str) -> String {
        match &self.key {
            Some(key) => format!("{var}[{key}]"),
            None => format!("{var}.{}", self.method),
        }
    }
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let cmp = compare(source, node)?;
    let selector = method_node(node)?;
    let msg = cmp.message(&node_text(source, selector));
    let fix = format!("{}{}", cmp.replacement, cmp.instead());
    let (start, end) = (selector.start_byte(), node.end_byte());
    Some(Hit::new(start, end, msg).edit(start, end, fix))
}

impl Cop for CompareWithBlock {
    fn name(&self) -> &'static str {
        "Performance/CompareWithBlock"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"sort", b"sort!", b"min", b"max", b"minmax"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(self, source, offense(source, node), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(CompareWithBlock, "cops/performance/compare_with_block");
}
