//! RSpec/ExpectOutput — prefer `expect { }.to output` over `$stdout` / `$stderr` assignment.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, is_example, is_group,
};
use crate::cop::shared::{argument_nodes, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ExpectOutput;

fn stream_name(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    if node.kind() != "assignment" {
        return None;
    }
    let left = node.child_by_field_name("left")?;
    if left.kind() != "global_variable" {
        return None;
    }
    let name = node_bytes(source, left);
    if name == b"$stdout" {
        Some("stdout")
    } else if name == b"$stderr" {
        Some("stderr")
    } else {
        None
    }
}

fn inside_example(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.parent();
    while let Some(p) = cur {
        if matches!(p.kind(), "do_block" | "block") {
            if let Some(call) = p.parent() {
                if bare_rspec_call(source, call).is_some_and(is_example) {
                    return true;
                }
                if bare_rspec_call(source, call).is_some_and(is_group) {
                    return false;
                }
            }
        }
        cur = p.parent();
    }
    false
}

fn hook_runs_per_example(source: &SourceFile, call: Node<'_>) -> bool {
    let first = argument_nodes(call).into_iter().next();
    let scope = first.and_then(|a| {
        if matches!(a.kind(), "simple_symbol" | "symbol") {
            let b = node_bytes(source, a);
            Some(b.strip_prefix(b":").unwrap_or(b))
        } else {
            None
        }
    });
    !matches!(scope, Some(b"all" | b"context"))
}

fn in_example_scope(source: &SourceFile, node: Node<'_>) -> bool {
    if inside_example(source, node) {
        return true;
    }
    let mut cur = node.parent();
    while let Some(p) = cur {
        if matches!(p.kind(), "do_block" | "block") {
            if let Some(call) = p.parent() {
                if bare_rspec_call(source, call).is_some_and(is_example) {
                    return true;
                }
                if bare_rspec_call(source, call)
                    .is_some_and(|n| matches!(n, b"before" | b"after" | b"around"))
                    && hook_runs_per_example(source, call)
                {
                    return true;
                }
                if bare_rspec_call(source, call).is_some_and(is_group) {
                    return false;
                }
            }
        }
        cur = p.parent();
    }
    false
}

impl Cop for ExpectOutput {
    fn name(&self) -> &'static str {
        "RSpec/ExpectOutput"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(stream) = stream_name(source, node) else {
            return;
        };
        if !in_example_scope(source, node) {
            return;
        }
        let left = node.child_by_field_name("left").unwrap_or(node);
        let (line, col) = source.offset_to_line_col(left.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            format!(
                "Use `expect {{ ... }}.to output(...).to_{stream}` instead of mutating ${stream}."
            ),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ExpectOutput, "cops/rspec/expect_output");
}