//! RSpec/DescribeClass — top-level describe first arg should be a constant.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, is_top_level_group, string_lit_text,
};
use crate::cop::rspec::metadata_args::{self, pair_key_bytes};
use crate::cop::shared::{argument_nodes, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::{SourceFile, utf8_byte_index_to_column};

pub struct DescribeClass;
const MSG: &str = "The first argument to describe should be the class or module being tested.";

const DEFAULT_IGNORED: &[&[u8]] = &[
    b"channel", b"controller", b"helper", b"job", b"mailer", b"model",
    b"request", b"routing", b"view", b"feature", b"system", b"task",
];

fn const_like_string(text: &str) -> bool {
    let mut rest = text;
    if let Some(stripped) = rest.strip_prefix("::") {
        rest = stripped;
    }
    let Some(head) = rest.split("::").next() else {
        return false;
    };
    let mut chars = head.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_uppercase() && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn type_value_ignored(source: &SourceFile, value: Node<'_>) -> bool {
    let key = node_bytes(source, value)
        .strip_prefix(b":")
        .unwrap_or(node_bytes(source, value));
    DEFAULT_IGNORED.iter().any(|&i| i == key)
        || string_lit_text(source, value).is_some_and(|t| DEFAULT_IGNORED.iter().any(|&i| i == t.as_bytes()))
}

fn pair_is_ignored_type(source: &SourceFile, pair: Node<'_>) -> bool {
    pair_key_bytes(source, pair) == Some(b"type")
        && pair
            .child_by_field_name("value")
            .is_some_and(|v| type_value_ignored(source, v))
}

fn ignored_type(source: &SourceFile, node: Node<'_>) -> bool {
    metadata_args::from_call(source, node)
        .is_some_and(|meta| meta.pairs.iter().any(|pair| pair_is_ignored_type(source, *pair)))
}

fn const_like_node(node: Node<'_>) -> bool {
    matches!(node.kind(), "constant" | "scope_resolution")
}

fn bad_first_arg<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let first = argument_nodes(node).into_iter().next()?;
    if const_like_node(first) {
        return None;
    }
    if string_lit_text(source, first).is_some_and(const_like_string) {
        return None;
    }
    Some(first)
}

fn describe_offense<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if bare_rspec_call(source, node) != Some(b"describe") {
        return None;
    }
    if !is_top_level_group(source, node) || ignored_type(source, node) {
        return None;
    }
    bad_first_arg(source, node)
}

impl Cop for DescribeClass {
    fn name(&self) -> &'static str {
        "RSpec/DescribeClass"
    }
    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }
    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }
    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"describe"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(first) = describe_offense(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(first.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        diag.highlight_length = utf8_byte_index_to_column(
            &source.as_bytes()[first.start_byte()..first.end_byte()],
        )
        .max(1);
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DescribeClass, "cops/rspec/describe_class");
}
