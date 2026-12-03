//! RSpec/DescribeClass — top-level describe first arg should be a constant.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, is_top_level_group, string_lit_text,
};
use crate::cop::rspec::metadata_args::{self, pair_key_bytes};
use crate::cop::shared::{argument_nodes, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct DescribeClass;
const MSG: &str = "The first argument to describe should be the class or module being tested.";

const DEFAULT_IGNORED: &[&[u8]] = &[
    b"channel", b"controller", b"helper", b"job", b"mailer", b"model",
    b"request", b"routing", b"view", b"feature", b"system", b"task",
];

fn const_like_string(text: &str) -> bool {
    let mut rest = text;
    if let Some(stripped) = rest.strip_prefix("::") { rest = stripped; }
    let Some(head) = rest.split("::").next() else { return false; };
    let mut chars = head.chars();
    let Some(first) = chars.next() else { return false; };
    if !first.is_ascii_uppercase() { return false; }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn ignored_type(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(meta) = metadata_args::from_call(source, node) else { return false; };
    meta.pairs.iter().any(|pair| {
        pair_key_bytes(source, *pair) == Some(b"type")
            && pair.child_by_field_name("value").is_some_and(|v| {
                let b = node_bytes(source, v);
                let key = b.strip_prefix(b":").unwrap_or(b);
                DEFAULT_IGNORED.iter().any(|&i| i == key)
                    || string_lit_text(source, v).is_some_and(|t| {
                        DEFAULT_IGNORED.iter().any(|&i| i == t.as_bytes())
                    })
            })
    })
}

impl Cop for DescribeClass {
    fn name(&self) -> &'static str { "RSpec/DescribeClass" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }
    fn interested_call_names(&self) -> &'static [&'static [u8]] { &[b"describe"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if bare_rspec_call(source, node) != Some(b"describe") { return; }
        if !is_top_level_group(source, node) { return; }
        if ignored_type(source, node) { return; }
        let Some(first) = argument_nodes(node).into_iter().next() else { return; };
        if first.kind() == "constant" { return; }
        if string_lit_text(source, first).is_some_and(const_like_string) { return; }
        let (line, col) = source.offset_to_line_col(first.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DescribeClass, "cops/rspec/describe_class");
}
