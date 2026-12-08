//! RSpec/Yield — prefer `.and_yield` on stubs over yielding in a block.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct Yield;

const MSG: &str = "Use `.and_yield`.";

fn contains_receive(source: &SourceFile, node: Node<'_>) -> bool {
    if matches!(node.kind(), "call" | "command")
        && call_method_name(source, node) == Some(b"receive")
    {
        return true;
    }
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        if contains_receive(source, child) {
            return true;
        }
    }
    false
}

fn stub_block_parent<'a>(source: &SourceFile, block: Node<'a>) -> Option<Node<'a>> {
    let call = block.parent()?;
    if !matches!(call.kind(), "call" | "command") {
        return None;
    }
    if contains_receive(source, call) {
        Some(call)
    } else {
        None
    }
}

fn ampersand_param_name(raw: &[u8]) -> Option<Vec<u8>> {
    let pos = raw.iter().position(|&b| b == b'&')?;
    let name = &raw[pos + 1..];
    let end = name
        .iter()
        .position(|&b| !b.is_ascii_alphanumeric() && b != b'_')
        .unwrap_or(name.len());
    (end > 0).then(|| name[..end].to_vec())
}

fn block_param_from_child(source: &SourceFile, child: Node<'_>) -> Option<Vec<u8>> {
    if child.kind() != "block_parameter" {
        return None;
    }
    let mut c2 = child.walk();
    for n in child.named_children(&mut c2) {
        if n.kind() == "identifier" {
            return Some(node_bytes(source, n).to_vec());
        }
    }
    ampersand_param_name(node_bytes(source, child))
}

fn block_param_name(source: &SourceFile, block: Node<'_>) -> Option<Vec<u8>> {
    // RuboCop: `(args (blockarg $_))` — only a sole `&block` param, not `|*a, &b|`.
    let params = block.child_by_field_name("parameters")?;
    let kids: Vec<_> = {
        let mut cur = params.walk();
        params
            .named_children(&mut cur)
            .filter(|c| c.kind() != ",")
            .collect()
    };
    if kids.len() != 1 {
        return None;
    }
    block_param_from_child(source, kids[0])
}

fn yields_via_call(source: &SourceFile, body: Node<'_>, param: &[u8]) -> bool {
    if !matches!(body.kind(), "call" | "command") {
        return false;
    }
    if call_method_name(source, body) != Some(b"call") {
        return false;
    }
    let Some(recv) = call_receiver(body) else {
        return false;
    };
    recv.kind() == "identifier" && node_bytes(source, recv) == param
}

fn stmt_body(block: Node<'_>) -> Vec<Node<'_>> {
    let Some(body) = block.child_by_field_name("body") else {
        return Vec::new();
    };
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .filter(|n| n.kind() != "comment")
            .collect()
    } else {
        vec![body]
    }
}

fn block_yields(source: &SourceFile, block: Node<'_>) -> bool {
    let Some(param) = block_param_name(source, block) else {
        return false;
    };
    let stmts = stmt_body(block);
    !stmts.is_empty() && stmts.iter().all(|n| yields_via_call(source, *n, &param))
}

impl Cop for Yield {
    fn name(&self) -> &'static str {
        "RSpec/Yield"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["do_block", "block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if stub_block_parent(source, node).is_none() || !block_yields(source, node) {
            return;
        }
        // Highlight from `{`/`do` through end — match RuboCop block_range
        let begin = node.child_by_field_name("begin").unwrap_or(node);
        let (line, col) = source.offset_to_line_col(begin.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        diag.highlight_length = node.end_byte().saturating_sub(begin.start_byte()).max(1);
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Yield, "cops/rspec/yield_cop");
}
