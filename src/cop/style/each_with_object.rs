//! Style/EachWithObject — `inject` / `reduce` → `each_with_object`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, for_each_descendant, method_node, node_bytes, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EachWithObject;

fn block_call<'a>(block: Node<'a>) -> Option<Node<'a>> {
    let p = block.parent()?;
    matches!(p.kind(), "call" | "command" | "command_call").then_some(p)
}

fn inject_reduce(source: &SourceFile, call: Node<'_>) -> Option<&'static [u8]> {
    match call_method_name(source, call)? {
        b"inject" => Some(b"inject"), b"reduce" => Some(b"reduce"), _ => None,
    }
}

fn basic_initial(arg: Node<'_>) -> bool {
    // RuboCop `basic_literal?` — excludes composite array/hash.
    matches!(
        arg.kind(),
        "integer"
            | "float"
            | "symbol"
            | "simple_symbol"
            | "true"
            | "false"
            | "nil"
            | "string"
            | "heredoc_beginning"
    )
}

fn block_pair<'a>(source: &'a SourceFile, block: Node<'_>) -> Option<(&'a [u8], &'a [u8])> {
    let params = block.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    let ids: Vec<_> = params.named_children(&mut cur).filter(|c| c.kind() == "identifier").map(|c| node_bytes(source, c)).collect();
    (ids.len() == 2).then_some((ids[0], ids[1]))
}

fn last_stmt(body: Node<'_>) -> Option<Node<'_>> {
    match body.kind() {
        "begin" | "body_statement" | "block_body" => {
            let mut cur = body.walk();
            body.named_children(&mut cur).last()
        }
        _ => Some(body),
    }
}

fn assigns_acc(source: &SourceFile, n: Node<'_>, acc: &[u8]) -> bool {
    let left = match n.kind() { "assignment" | "operator_assignment" => n.child_by_field_name("left"), _ => None };
    left.is_some_and(|l| l.kind() == "identifier" && node_bytes(source, l) == acc)
}

fn acc_reassigned(source: &SourceFile, body: Node<'_>, acc: &[u8]) -> bool {
    let mut hit = false;
    for_each_descendant(body, |n| { if assigns_acc(source, n, acc) { hit = true; } });
    hit
}

fn uses_it(source: &SourceFile, body: Node<'_>) -> bool {
    let mut hit = false;
    for_each_descendant(body, |n| {
        if n.kind() == "identifier" && node_bytes(source, n) == b"it"
            && !n.parent().and_then(method_node).is_some_and(|m| m.id() == n.id()) { hit = true; }
    });
    hit
}

fn non_literal_init(call: Node<'_>) -> bool {
    argument_nodes(call)
        .first()
        .is_some_and(|init| !basic_initial(*init))
}

fn report(
    cop: &EachWithObject,
    source: &SourceFile,
    call: Node<'_>,
    method: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let meth_s = std::str::from_utf8(method).unwrap_or("inject");
    let sel = call.child_by_field_name("method").unwrap_or(call);
    let (line, col) = source.offset_to_line_col(sel.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Use `each_with_object` instead of `{meth_s}`."),
    );
    if push_replace(
        corrections,
        sel.start_byte(),
        sel.end_byte(),
        "each_with_object",
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn pair_ok(source: &SourceFile, call: Node<'_>, block: Node<'_>, body: Node<'_>) -> bool {
    let Some((acc, _)) = block_pair(source, block) else { return false };
    let Some(ret) = last_stmt(body) else { return false };
    if node_bytes(source, ret) != acc || acc_reassigned(source, body, acc) { return false; }
    non_literal_init(call)
}

fn numblock_ok(source: &SourceFile, call: Node<'_>, block: Node<'_>, body: Node<'_>) -> bool {
    if block.child_by_field_name("parameters").is_some() || uses_it(source, body) { return false; }
    let Some(ret) = last_stmt(body) else { return false };
    node_bytes(source, ret) == b"_1" && non_literal_init(call)
}

impl Cop for EachWithObject {
    fn name(&self) -> &'static str { "Style/EachWithObject" }
    fn supports_autocorrect(&self) -> bool { true }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["block", "do_block"] }
    fn check_node(
        &self,
        source: &SourceFile,
        block: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(call) = block_call(block) else {
            return;
        };
        let Some(body) = block.child_by_field_name("body") else {
            return;
        };
        let Some(method) = inject_reduce(source, call) else {
            return;
        };
        if !pair_ok(source, call, block, body) && !numblock_ok(source, call, block, body) {
            return;
        }
        report(self, source, call, method, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests { use super::*; crate::cop_fixture_tests!(EachWithObject, "cops/style/each_with_object"); }