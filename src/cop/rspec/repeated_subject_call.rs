//! RSpec/RepeatedSubjectCall — repeated bare `subject` inside `expect { ... }`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, first_sym_arg, is_example, is_group,
};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, for_each_descendant, node_bytes,
};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RepeatedSubjectCall;

const MSG: &str = "Calls to subject are memoized, this block is misleading";

fn group_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .filter(|c| c.kind() != "comment")
            .collect()
    } else {
        vec![body]
    }
}

fn subject_names(source: &SourceFile, body: Node<'_>) -> Vec<Vec<u8>> {
    let mut names = vec![b"subject".to_vec()];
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
        }
    }
    names
}

fn is_subject_name(source: &SourceFile, node: Node<'_>, names: &[Vec<u8>]) -> bool {
    let bytes = match node.kind() {
        "identifier" => node_bytes(source, node),
        "call" | "command" => {
            if call_receiver(node).is_some() {
                return false;
            }
            match call_method_name(source, node) {
                Some(m) => m,
                None => return false,
            }
        }
        _ => return false,
    };
    names.iter().any(|n| n.as_slice() == bytes)
}

fn block_has_subject(source: &SourceFile, block: Node<'_>, names: &[Vec<u8>]) -> bool {
    let body = block.child_by_field_name("body").unwrap_or(block);
    let mut found = false;
    for_each_descendant(body, |n| {
        if found {
            return;
        }
        if is_subject_name(source, n, names) {
            // Avoid matching method name fields inside other calls twice:
            // only accept identifier nodes or bare calls.
            if n.kind() == "identifier" {
                // Skip if this identifier is the method of a call with receiver
                if let Some(p) = n.parent() {
                    if matches!(p.kind(), "call" | "command") && call_receiver(p).is_some() {
                        return;
                    }
                }
                found = true;
            } else if matches!(n.kind(), "call" | "command") {
                found = true;
            }
        }
    });
    found
}

fn expect_block_arg(expect: Node<'_>) -> Option<Node<'_>> {
    call_block(expect).or_else(|| {
        argument_nodes(expect)
            .into_iter()
            .find(|a| matches!(a.kind(), "do_block" | "block"))
    })
}

fn expect_to_call<'a>(source: &SourceFile, stmt: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, stmt) != Some(b"to") {
        return None;
    }
    let expect = call_receiver(stmt)?;
    (call_method_name(source, expect) == Some(b"expect")).then_some(expect)
}

fn expect_change_block<'a>(
    source: &'a SourceFile,
    stmt: Node<'a>,
    names: &[Vec<u8>],
) -> Option<Node<'a>> {
    let expect = expect_to_call(source, stmt)?;
    let blk = expect_block_arg(expect)?;
    block_has_subject(source, blk, names).then_some(expect)
}

fn stmt_is_bare_subject(source: &SourceFile, stmt: Node<'_>, names: &[Vec<u8>]) -> bool {
    is_subject_name(source, stmt, names)
}

fn scan_example(
    source: &SourceFile,
    example: Node<'_>,
    names: &[Vec<u8>],
    cop: &RepeatedSubjectCall,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(body) = call_block(example).and_then(block_body) else {
        return;
    };
    let mut seen = false;
    for stmt in group_stmts(body) {
        if stmt_is_bare_subject(source, stmt, names) {
            seen = true;
            continue;
        }
        if seen {
            if let Some(at) = expect_change_block(source, stmt, names) {
                let (line, col) = source.offset_to_line_col(at.start_byte());
                diagnostics.push(cop.diagnostic(source, line, col, MSG.into()));
            }
        }
    }
}

fn walk_group(
    source: &SourceFile,
    group: Node<'_>,
    inherited: &mut Vec<Vec<u8>>,
    cop: &RepeatedSubjectCall,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(body) = call_block(group).and_then(block_body) else {
        return;
    };
    let base = inherited.len();
    inherited.extend(subject_names(source, body));
    for stmt in group_stmts(body) {
        if !matches!(stmt.kind(), "call" | "command") {
            continue;
        }
        let method = bare_rspec_call(source, stmt).unwrap_or(b"");
        if is_group(method) {
            walk_group(source, stmt, inherited, cop, diagnostics);
        } else if is_example(method) {
            scan_example(source, stmt, inherited, cop, diagnostics);
        }
    }
    inherited.truncate(base);
}

impl Cop for RepeatedSubjectCall {
    fn name(&self) -> &'static str {
        "RSpec/RepeatedSubjectCall"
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
        if !bare_rspec_call(source, node).is_some_and(is_group) {
            return;
        }
        let mut names = Vec::new();
        walk_group(source, node, &mut names, self, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RepeatedSubjectCall, "cops/rspec/repeated_subject_call");
}
