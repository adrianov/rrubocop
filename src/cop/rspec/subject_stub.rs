//! RSpec/SubjectStub — do not stub methods on the subject under test.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, first_sym_arg, group_stmts,
    is_example, is_group, is_runner,
};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SubjectStub;

const MSG: &str = "Do not stub methods of the object under test.";

fn collect_subjects(source: &SourceFile, body: Node<'_>, names: &mut Vec<Vec<u8>>) {
    for stmt in group_stmts(body) {
        if !matches!(stmt.kind(), "call" | "command") {
            continue;
        }
        let method = bare_rspec_call(source, stmt)
            .or_else(|| call_method_name(source, stmt))
            .unwrap_or(b"");
        if !matches!(method, b"subject" | b"subject!") {
            continue;
        }
        names.push(
            first_sym_arg(source, stmt)
                .map(|s| s.to_vec())
                .unwrap_or_else(|| b"subject".to_vec()),
        );
    }
}

fn id_is_subject(source: &SourceFile, target: Node<'_>, names: &[Vec<u8>]) -> bool {
    target.kind() == "identifier" && names.iter().any(|n| n.as_slice() == node_bytes(source, target))
}

fn bare_subject_target(source: &SourceFile, target: Node<'_>, names: &[Vec<u8>]) -> bool {
    call_method_name(source, target) == Some(b"subject")
        && call_receiver(target).is_none()
        && names.iter().any(|n| n == b"subject")
}

fn stub_target(source: &SourceFile, allow: Node<'_>, names: &[Vec<u8>]) -> bool {
    if !matches!(call_method_name(source, allow), Some(b"allow" | b"expect")) {
        return false;
    }
    let Some(target) = argument_nodes(allow).into_iter().next() else {
        return false;
    };
    id_is_subject(source, target, names) || bare_subject_target(source, target, names)
}

fn stub_matcher(method: &[u8]) -> bool {
    matches!(
        method,
        b"receive" | b"receive_messages" | b"receive_message_chain" | b"have_received"
    )
}

fn stub_call(source: &SourceFile, node: Node<'_>, names: &[Vec<u8>]) -> bool {
    if !is_runner(call_method_name(source, node).unwrap_or(b"")) {
        return false;
    }
    let Some(allow) = call_receiver(node) else {
        return false;
    };
    if !stub_target(source, allow, names) {
        return false;
    }
    argument_nodes(node)
        .into_iter()
        .next()
        .and_then(|m| call_method_name(source, m))
        .is_some_and(stub_matcher)
}

fn push_stub_offense(
    source: &SourceFile,
    cop: &SubjectStub,
    allow: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(allow.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.into());
    diag.highlight_length = allow.end_byte().saturating_sub(allow.start_byte()).max(1);
    diagnostics.push(diag);
}

/// Locals assigned in the example shadow subject helpers (RuboCop uses lvar vs send).
fn assigned_names(source: &SourceFile, body: Node<'_>) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for stmt in group_stmts(body) {
        if stmt.kind() != "assignment" {
            continue;
        }
        let Some(left) = stmt.child_by_field_name("left") else {
            continue;
        };
        if left.kind() == "identifier" {
            out.push(node_bytes(source, left).to_vec());
        }
    }
    out
}

fn unshadowed_names(source: &SourceFile, body: Node<'_>, names: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let shadowed = assigned_names(source, body);
    names
        .iter()
        .filter(|n| !shadowed.iter().any(|s| s == *n))
        .cloned()
        .collect()
}

fn scan_example_body(
    source: &SourceFile,
    body: Node<'_>,
    names: &[Vec<u8>],
    cop: &SubjectStub,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let effective = unshadowed_names(source, body, names);
    for stmt in group_stmts(body) {
        if matches!(stmt.kind(), "call" | "command") && stub_call(source, stmt, &effective) {
            if let Some(allow) = call_receiver(stmt) {
                push_stub_offense(source, cop, allow, diagnostics);
            }
        } else if matches!(stmt.kind(), "do_block" | "block") {
            if let Some(inner) = stmt.child_by_field_name("body") {
                scan_example_body(source, inner, &effective, cop, diagnostics);
            }
        }
    }
}

fn walk_stmt(
    source: &SourceFile,
    stmt: Node<'_>,
    names: &mut Vec<Vec<u8>>,
    cop: &SubjectStub,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if !matches!(stmt.kind(), "call" | "command") {
        return;
    }
    let method = bare_rspec_call(source, stmt).unwrap_or(b"");
    if is_group(method) {
        walk_group(source, stmt, names, cop, diagnostics);
    } else if is_example(method) {
        if let Some(ex_body) = call_block(stmt).and_then(block_body) {
            scan_example_body(source, ex_body, names, cop, diagnostics);
        }
    }
}

fn walk_group(
    source: &SourceFile,
    group: Node<'_>,
    names: &mut Vec<Vec<u8>>,
    cop: &SubjectStub,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(body) = call_block(group).and_then(block_body) else {
        return;
    };
    let base = names.len();
    collect_subjects(source, body, names);
    for stmt in group_stmts(body) {
        walk_stmt(source, stmt, names, cop, diagnostics);
    }
    names.truncate(base);
}

impl Cop for SubjectStub {
    fn name(&self) -> &'static str {
        "RSpec/SubjectStub"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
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
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if bare_rspec_call(source, node).is_some_and(is_group) {
            walk_group(source, node, &mut Vec::new(), self, diagnostics);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SubjectStub, "cops/rspec/subject_stub");
}