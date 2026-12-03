//! Style/SymbolProc — prefer `&:method` over single-call blocks.
//! Covers default RuboCop behavior; skips exotic ActiveSupport / hash edges.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, named_kids, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SymbolProc;

const MSG: &str =
    "Pass `&:%<method>s` as an argument to `%<block_method>s` instead of a block.";

const DEFAULT_ALLOWED: &[&str] = &["define_method"];

impl Cop for SymbolProc {
    fn name(&self) -> &'static str {
        "Style/SymbolProc"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some((dispatch, method_name)) = match_symbol_proc(source, node) else {
            return;
        };
        if skip(source, dispatch, node, config) {
            return;
        }
        let Some(block_method) = call_method_name(source, dispatch) else {
            return;
        };
        let msg = MSG
            .replace("%<method>s", std::str::from_utf8(method_name).unwrap_or(""))
            .replace(
                "%<block_method>s",
                std::str::from_utf8(block_method).unwrap_or(""),
            );
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, msg));
    }
}

fn skip(source: &SourceFile, dispatch: Node<'_>, block: Node<'_>, config: &CopConfig) -> bool {
    let Some(name) = call_method_name(source, dispatch) else {
        return true;
    };
    if method_allowed(config, name) {
        return true;
    }
    if config.get_bool("AllowMethodsWithArguments", false) && !argument_nodes(dispatch).is_empty()
    {
        return true;
    }
    if config.get_bool("AllowComments", false) && block_has_comment(block) {
        return true;
    }
    unsafe_receiver(source, dispatch)
}

fn method_allowed(config: &CopConfig, name: &[u8]) -> bool {
    let Ok(s) = std::str::from_utf8(name) else {
        return false;
    };
    match config.options.get("AllowedMethods") {
        Some(v) => v
            .as_sequence()
            .is_some_and(|items| items.iter().any(|i| i.as_str() == Some(s))),
        None => DEFAULT_ALLOWED.contains(&s),
    }
}

fn unsafe_receiver(source: &SourceFile, dispatch: Node<'_>) -> bool {
    let Some(recv) = call_receiver(dispatch) else {
        return false;
    };
    let name = call_method_name(source, dispatch).unwrap_or(b"");
    (recv.kind() == "hash" && matches!(name, b"reject" | b"select"))
        || (recv.kind() == "array" && matches!(name, b"min" | b"max"))
}

fn block_has_comment(block: Node<'_>) -> bool {
    let mut found = false;
    walk(block, &mut |n| {
        if n.kind() == "comment" {
            found = true;
        }
    });
    found
}

fn match_symbol_proc<'a>(
    source: &'a SourceFile,
    block: Node<'a>,
) -> Option<(Node<'a>, &'a [u8])> {
    let dispatch = block_dispatch(block)?;
    let call = sole_call(block.child_by_field_name("body")?)?;
    let method = call_method_name(source, call)?;
    if call_has_args(call) {
        return None;
    }
    let recv = call_receiver(call)?;
    receiver_is_block_arg(source, block, recv).then_some((dispatch, method))
}

fn call_has_args(call: Node<'_>) -> bool {
    call.child_by_field_name("arguments").is_some_and(|a| {
        let mut cur = a.walk();
        a.named_children(&mut cur).next().is_some()
    })
}

fn block_dispatch(block: Node<'_>) -> Option<Node<'_>> {
    let parent = block.parent()?;
    matches!(parent.kind(), "call" | "command" | "command_call").then_some(parent)
}

fn sole_call(body: Node<'_>) -> Option<Node<'_>> {
    match body.kind() {
        "call" | "command" | "command_call" => Some(body),
        _ => {
            let kids = named_kids(body);
            (kids.len() == 1 && matches!(kids[0].kind(), "call" | "command" | "command_call"))
                .then_some(kids[0])
        }
    }
}

fn receiver_is_block_arg(source: &SourceFile, block: Node<'_>, recv: Node<'_>) -> bool {
    if recv.kind() != "identifier" {
        return false;
    }
    let name = node_bytes(source, recv);
    if let Some(params) = block.child_by_field_name("parameters") {
        let kids = named_kids(params);
        return kids.len() == 1
            && kids[0].kind() == "identifier"
            && node_bytes(source, kids[0]) == name
            && !node_bytes(source, params).contains(&b',');
    }
    // numblock / itblock — no parameters node
    matches!(name, b"_1" | b"it")
}

fn walk(node: Node<'_>, f: &mut impl FnMut(Node<'_>)) {
    f(node);
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        walk(child, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SymbolProc, "cops/style/symbol_proc");
}
