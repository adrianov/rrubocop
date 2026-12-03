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

fn expects_var(source: &SourceFile, expect: Node<'_>, var: &[u8]) -> bool {
    argument_nodes(expect)
        .into_iter()
        .next()
        .is_some_and(|a| a.kind() == "identifier" && node_bytes(source, a) == var)
}

fn have_received_matcher(source: &SourceFile, to_call: Node<'_>) -> bool {
    argument_nodes(to_call)
        .into_iter()
        .next()
        .is_some_and(|m| call_method_name(source, m) == Some(b"have_received"))
}

fn have_received_on(source: &SourceFile, body: Node<'_>, var: &[u8]) -> bool {
    let mut found = false;
    crate::cop::shared::for_each_descendant(body, |n| {
        if found || call_method_name(source, n) != Some(b"to") {
            return;
        }
        let Some(expect) = call_receiver(n).filter(|e| call_method_name(source, *e) == Some(b"expect"))
        else {
            return;
        };
        if !expects_var(source, expect, var) || !have_received_matcher(source, n) {
            return;
        }
        found = true;
    });
    found
}

fn correct_spy(
    double_call: Node<'_>,
    right: Node<'_>,
    cop: &InstanceSpy,
    diag: &mut Diagnostic,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let meth = method_node(double_call).unwrap_or(double_call);
    if push_replace(
        corrections,
        meth.start_byte(),
        meth.end_byte(),
        "instance_spy",
        cop.name(),
    ) {
        diag.corrected = true;
    }
    if right.end_byte() > double_call.end_byte()
        && push_replace(
            corrections,
            double_call.end_byte(),
            right.end_byte(),
            "",
            cop.name(),
        )
    {
        diag.corrected = true;
    }
}

fn check_assignment(
    source: &SourceFile,
    stmt: Node<'_>,
    body: Node<'_>,
    cop: &InstanceSpy,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(var) = assignment_name(source, stmt) else {
        return;
    };
    let Some(right) = stmt.child_by_field_name("right") else {
        return;
    };
    let Some(double_call) = null_double(source, right) else {
        return;
    };
    if !have_received_on(source, body, var) {
        return;
    }
    let (line, col) = source.offset_to_line_col(
        method_node(double_call)
            .unwrap_or(double_call)
            .start_byte(),
    );
    let mut diag = cop.diagnostic(source, line, col, MSG.into());
    correct_spy(double_call, right, cop, &mut diag, corrections);
    diagnostics.push(diag);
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
            if stmt.kind() == "assignment" {
                check_assignment(source, stmt, body, self, diagnostics, &mut corrections);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(InstanceSpy, "cops/rspec/instance_spy");
}