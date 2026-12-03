//! RSpec/InstanceSpy — `instance_spy` instead of `instance_double(…).as_null_object`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, is_example};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_bytes, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct InstanceSpy;

const MSG: &str = "Use `instance_spy` when you check your double with `have_received`.";

fn assignment_name<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    if node.kind() != "assignment" {
        return None;
    }
    let left = node.child_by_field_name("left")?;
    (left.kind() == "identifier").then(|| node_bytes(source, left))
}

fn null_double<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node) != Some(b"as_null_object") {
        return None;
    }
    let recv = call_receiver(node)?;
    (call_method_name(source, recv) == Some(b"instance_double")).then(|| recv)
}

fn have_received_on(source: &SourceFile, body: Node<'_>, var: &[u8]) -> bool {
    let mut found = false;
    crate::cop::shared::for_each_descendant(body, |n| {
        if found || call_method_name(source, n) != Some(b"to") {
            return;
        }
        let Some(expect) = call_receiver(n) else {
            return;
        };
        if call_method_name(source, expect) != Some(b"expect") {
            return;
        }
        let arg = argument_nodes(expect).into_iter().next();
        if !arg.is_some_and(|a| a.kind() == "identifier" && node_bytes(source, a) == var) {
            return;
        }
        let matcher = argument_nodes(n).into_iter().next();
        if matcher.is_some_and(|m| call_method_name(source, m) == Some(b"have_received")) {
            found = true;
        }
    });
    found
}

impl Cop for InstanceSpy {
    fn name(&self) -> &'static str {
        "RSpec/InstanceSpy"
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

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if bare_rspec_call(source, node).is_none_or(|n| !is_example(n)) {
            return;
        }
        let Some(body) = call_block(node).and_then(block_body) else {
            return;
        };
        let mut cur = body.walk();
        for stmt in body.named_children(&mut cur) {
            if stmt.kind() != "assignment" {
                continue;
            }
            let Some(var) = assignment_name(source, stmt) else {
                continue;
            };
            let Some(right) = stmt.child_by_field_name("right") else {
                continue;
            };
            let Some(double_call) = null_double(source, right) else {
                continue;
            };
            if !have_received_on(source, body, var) {
                continue;
            }
            let meth = method_node(double_call).unwrap_or(double_call);
            let (line, col) = source.offset_to_line_col(meth.start_byte());
            let mut diag = self.diagnostic(source, line, col, MSG.into());
            if push_replace(
                &mut corrections,
                meth.start_byte(),
                meth.end_byte(),
                "instance_spy",
                self.name(),
            ) {
                diag.corrected = true;
            }
            if right.end_byte() > double_call.end_byte()
                && push_replace(
                    &mut corrections,
                    double_call.end_byte(),
                    right.end_byte(),
                    "",
                    self.name(),
                )
            {
                diag.corrected = true;
            }
            diagnostics.push(diag);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(InstanceSpy, "cops/rspec/instance_spy");
}