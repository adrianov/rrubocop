//! RSpec/Eq — prefer `eq` over `be ==`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, is_runner};
use crate::cop::shared::{argument_nodes, call_method_name, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct Eq;

const MSG: &str = "Use `eq` instead of `be ==` to compare objects.";

fn binary_be_eq(source: &SourceFile, matcher: Node<'_>) -> Option<(usize, usize)> {
    let left = matcher.child_by_field_name("left")?;
    let op = matcher.child_by_field_name("operator")?;
    if node_bytes(source, left) == b"be" && node_bytes(source, op) == b"==" {
        Some((left.start_byte(), op.end_byte()))
    } else {
        None
    }
}

fn call_be_eq(source: &SourceFile, matcher: Node<'_>) -> Option<(usize, usize)> {
    if call_method_name(source, matcher) != Some(b"==") {
        return None;
    }
    let be = matcher.child_by_field_name("receiver")?;
    let be_ok = call_method_name(source, be) == Some(b"be") || node_bytes(source, be) == b"be";
    if !be_ok {
        return None;
    }
    Some((
        be.start_byte(),
        matcher
            .child_by_field_name("method")
            .unwrap_or(matcher)
            .end_byte(),
    ))
}

fn be_equals_range(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize)> {
    if !is_runner(call_method_name(source, node)?) {
        return None;
    }
    let matcher = argument_nodes(node).into_iter().next()?;
    if matcher.kind() == "binary" {
        return binary_be_eq(source, matcher);
    }
    call_be_eq(source, matcher)
}

impl Cop for Eq {
    fn name(&self) -> &'static str {
        "RSpec/Eq"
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

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to", b"not_to", b"to_not"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((start, end)) = be_equals_range(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        if push_replace(&mut corrections, start, end, "eq", self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Eq, "cops/rspec/eq");
}