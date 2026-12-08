//! RSpec/ExpectChange — `change(Foo, :bar)` vs `change { Foo.bar }`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, block_body};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_bytes, node_text,
    push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ExpectChange;

fn sym_text(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if !matches!(node.kind(), "simple_symbol" | "symbol") {
        return None;
    }
    let b = node_bytes(source, node);
    std::str::from_utf8(b.strip_prefix(b":").unwrap_or(b))
        .ok()
        .map(str::to_string)
}

fn call_change_args(source: &SourceFile, node: Node<'_>) -> Option<(String, String)> {
    if call_method_name(source, node) != Some(b"change") || call_receiver(node).is_some() {
        return None;
    }
    let args = argument_nodes(node);
    if args.len() != 2 {
        return None;
    }
    Some((node_text(source, args[0]), sym_text(source, args[1])?))
}

fn block_inner_send(body: Node<'_>) -> Option<Node<'_>> {
    let stmt = if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .find(|n| n.kind() != "comment")?
    } else {
        body
    };
    matches!(stmt.kind(), "call" | "command").then_some(stmt)
}

fn block_change_send(block: Node<'_>) -> Option<Node<'_>> {
    let send = block_inner_send(block_body(block)?)?;
    argument_nodes(send).is_empty().then_some(send)
}

fn block_change_pair(source: &SourceFile, block: Node<'_>) -> Option<(String, String)> {
    let send = block_change_send(block)?;
    // RuboCop matches const/`send` only — not locals. Tree-sitter cannot
    // tell a local from a bare method, so keep constants to avoid FPs.
    let recv = call_receiver(send)
        .filter(|r| matches!(r.kind(), "constant" | "scope_resolution"))?;
    let meth = call_method_name(source, send)?;
    Some((
        node_text(source, recv),
        std::str::from_utf8(meth).ok()?.to_string(),
    ))
}

fn enclosing_change_call<'a>(source: &SourceFile, block: Node<'a>) -> Option<Node<'a>> {
    let mut p = block.parent();
    while let Some(cur) = p {
        if matches!(cur.kind(), "call" | "command")
            && call_method_name(source, cur) == Some(b"change")
        {
            return Some(cur);
        }
        p = cur.parent();
    }
    None
}

fn prefer_block(
    cop: &ExpectChange,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) -> bool {
    let Some((obj, attr)) = call_change_args(source, node) else {
        return false;
    };
    report(
        cop,
        source,
        node,
        node.start_byte(),
        node.end_byte(),
        format!("Prefer `change {{ {obj}.{attr} }}`."),
        format!("change {{ {obj}.{attr} }}"),
        diagnostics,
        corrections,
    );
    true
}

fn prefer_method(
    cop: &ExpectChange,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if !matches!(node.kind(), "do_block" | "block") {
        return;
    }
    let Some(call) = enclosing_change_call(source, node) else {
        return;
    };
    let Some((obj, attr)) = block_change_pair(source, node) else {
        return;
    };
    report(
        cop,
        source,
        call,
        call.start_byte(),
        call.end_byte(),
        format!("Prefer `change({obj}, :{attr})`."),
        format!("change({obj}, :{attr})"),
        diagnostics,
        corrections,
    );
}

fn report(
    cop: &ExpectChange,
    source: &SourceFile,
    highlight: Node<'_>,
    start: usize,
    end: usize,
    msg: String,
    repl: String,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(method_node(highlight).unwrap_or(highlight).start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg);
    if push_replace(corrections, start, end, repl, cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for ExpectChange {
    fn name(&self) -> &'static str {
        "RSpec/ExpectChange"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "do_block", "block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if config.get_str("EnforcedStyle", "method_call") == "block" {
            prefer_block(self, source, node, diagnostics, &mut corrections);
            return;
        }
        prefer_method(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ExpectChange, "cops/rspec/expect_change");
}
