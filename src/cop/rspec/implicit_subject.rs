//! RSpec/ImplicitSubject — implicit vs explicit `subject`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, block_body, is_example};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_bytes, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ImplicitSubject;

fn ident_is(source: &SourceFile, node: Node<'_>, names: &[&[u8]]) -> bool {
    node.kind() == "identifier" && names.iter().any(|&n| node_bytes(source, node) == n)
}

fn runner_implicit_recv<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let recv = call_receiver(node)?;
    call_method_name(source, node)
        .is_some_and(|m| matches!(m, b"to" | b"not_to" | b"to_not"))
        .then(|| recv)
        .filter(|r| ident_is(source, *r, &[b"is_expected", b"should", b"should_not"]))
}

fn bare_implicit<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_receiver(node).is_some() {
        return None;
    }
    call_method_name(source, node)
        .is_some_and(|m| matches!(m, b"should" | b"should_not" | b"is_expected"))
        .then(|| method_node(node).unwrap_or(node))
}

fn implicit_target<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    runner_implicit_recv(source, node).or_else(|| bare_implicit(source, node))
}

fn explicit_subject(source: &SourceFile, node: Node<'_>) -> bool {
    if call_method_name(source, node) != Some(b"expect") {
        return false;
    }
    argument_nodes(node).into_iter().next().is_some_and(|arg| {
        ident_is(source, arg, &[b"subject"])
            || (call_method_name(source, arg) == Some(b"subject") && call_receiver(arg).is_none())
    })
}

fn example_block<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.parent();
    while let Some(p) = cur {
        if matches!(p.kind(), "do_block" | "block") {
            if let Some(call) = p.parent().filter(|c| matches!(c.kind(), "call" | "command")) {
                if bare_rspec_call(source, call).is_some_and(is_example) {
                    return Some(p);
                }
            }
        }
        cur = p.parent();
    }
    None
}

fn its_example(source: &SourceFile, block: Node<'_>) -> bool {
    block
        .parent()
        .and_then(|c| bare_rspec_call(source, c))
        .is_some_and(|n| n == b"its")
}

fn single_line(block: Node<'_>) -> bool {
    block.kind() == "block"
}

fn single_statement(body: Node<'_>) -> bool {
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .filter(|n| n.kind() != "comment")
            .count()
            <= 1
    } else {
        true
    }
}

fn style_invalid(source: &SourceFile, node: Node<'_>, style: &str, block: Node<'_>) -> bool {
    match style {
        "require_implicit" => explicit_subject(source, node),
        "disallow" => implicit_target(source, node).is_some(),
        "single_line_only" => implicit_target(source, node).is_some() && !single_line(block),
        "single_statement_only" => {
            implicit_target(source, node).is_some()
                && block_body(block).is_none_or(|b| !single_statement(b))
        }
        _ => false,
    }
}

fn msg(style: &str) -> &'static str {
    if style == "require_implicit" {
        "Don't use explicit subject."
    } else {
        "Don't use implicit subject."
    }
}

fn implicit_fix(source: &SourceFile, at: Node<'_>) -> Option<(usize, usize, String)> {
    match node_bytes(source, at) {
        b"is_expected" => Some((at.start_byte(), at.end_byte(), "expect(subject)".into())),
        b"should" => Some((at.start_byte(), at.end_byte(), "expect(subject).to".into())),
        b"should_not" => Some((
            at.start_byte(),
            at.end_byte(),
            "expect(subject).not_to".into(),
        )),
        _ => None,
    }
}

fn autocorrect_range(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize, String)> {
    if let Some(at) = implicit_target(source, node) {
        return implicit_fix(source, at);
    }
    explicit_subject(source, node)
        .then(|| (node.start_byte(), node.end_byte(), "is_expected".into()))
}

fn highlight_node<'a>(source: &'a SourceFile, node: Node<'a>, style: &str) -> Node<'a> {
    if style == "require_implicit" {
        node
    } else {
        implicit_target(source, node).unwrap_or(node)
    }
}

fn report(
    cop: &ImplicitSubject,
    source: &SourceFile,
    node: Node<'_>,
    style: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let at = highlight_node(source, node, style);
    let (line, col) = source.offset_to_line_col(at.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg(style).into());
    if let Some((start, end, repl)) = autocorrect_range(source, node) {
        if push_replace(corrections, start, end, repl, cop.name()) {
            diag.corrected = true;
        }
    }
    diagnostics.push(diag);
}

impl Cop for ImplicitSubject {
    fn name(&self) -> &'static str {
        "RSpec/ImplicitSubject"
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
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let style = config.get_str("EnforcedStyle", "single_line_only");
        let Some(block) = example_block(source, node) else {
            return;
        };
        if its_example(source, block) || !style_invalid(source, node, style, block) {
            return;
        }
        report(self, source, node, style, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ImplicitSubject, "cops/rspec/implicit_subject");
}
