//! RSpec/SubjectStub — do not stub methods on the subject under test.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, first_sym_arg, is_example, is_group,
    is_runner,
};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SubjectStub;

const MSG: &str = "Do not stub methods of the object under test.";

fn group_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .filter(|c| c.kind() != "comment")
            .collect()
    } else {
        vec![body]
    }
}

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
        if let Some(sym) = first_sym_arg(source, stmt) {
            names.push(sym.to_vec());
        } else {
            names.push(b"subject".to_vec());
        }
    }
}

fn stub_target(source: &SourceFile, allow: Node<'_>, names: &[Vec<u8>]) -> bool {
    if !matches!(call_method_name(source, allow), Some(b"allow" | b"expect")) {
        return false;
    }
    let Some(target) = argument_nodes(allow).into_iter().next() else {
        return false;
    };
    if target.kind() == "identifier" {
        return names.iter().any(|n| n.as_slice() == node_bytes(source, target));
    }
    if call_method_name(source, target) == Some(b"subject") && call_receiver(target).is_none() {
        return names.iter().any(|n| n == b"subject");
    }
    false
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
        .is_some_and(|m| matches!(m, b"receive" | b"receive_messages" | b"receive_message_chain" | b"have_received"))
}

fn walk_group(source: &SourceFile, group: Node<'_>, names: &mut Vec<Vec<u8>>, cop: &SubjectStub, diagnostics: &mut Vec<Diagnostic>) {
    let Some(body) = call_block(group).and_then(block_body) else {
        return;
    };
    let base = names.len();
    collect_subjects(source, body, names);
    for stmt in group_stmts(body) {
        if !matches!(stmt.kind(), "call" | "command") {
            continue;
        }
        let method = bare_rspec_call(source, stmt).unwrap_or(b"");
        if is_group(method) {
            walk_group(source, stmt, names, cop, diagnostics);
            continue;
        }
        if is_example(method) {
            let Some(ex_body) = call_block(stmt).and_then(block_body) else {
                continue;
            };
            for_each_stmt_stub(source, ex_body, names, cop, diagnostics);
        }
    }
    names.truncate(base);
}

fn for_each_stmt_stub(
    source: &SourceFile,
    body: Node<'_>,
    names: &[Vec<u8>],
    cop: &SubjectStub,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for stmt in group_stmts(body) {
        if matches!(stmt.kind(), "call" | "command") && stub_call(source, stmt, names) {
            let Some(allow) = call_receiver(stmt) else {
                continue;
            };
            let (line, col) = source.offset_to_line_col(allow.start_byte());
            let mut diag = cop.diagnostic(source, line, col, MSG.into());
            diag.highlight_length = allow.end_byte().saturating_sub(allow.start_byte()).max(1);
            diagnostics.push(diag);
        } else if matches!(stmt.kind(), "do_block" | "block") {
            if let Some(inner) = stmt.child_by_field_name("body") {
                for_each_stmt_stub(source, inner, names, cop, diagnostics);
            }
        }
    }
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
        let Some(method) = bare_rspec_call(source, node) else {
            return;
        };
        if !is_group(method) {
            return;
        }
        let mut names = Vec::new();
        walk_group(source, node, &mut names, self, diagnostics);
        let _ = method_node;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SubjectStub, "cops/rspec/subject_stub");
}