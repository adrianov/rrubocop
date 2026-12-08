//! Style/SymbolProc — prefer `&:method` over single-call blocks.
//! Covers default RuboCop behavior; skips exotic ActiveSupport / hash edges.

mod detect;

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use detect::match_symbol_proc;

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
    // RuboCop SymbolProc skips lambda/proc/Proc.new when ActiveSupport is on.
    if config.get_bool("ActiveSupportExtensionsEnabled", false)
        && (matches!(name, b"lambda" | b"proc") || proc_new(source, dispatch))
    {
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

fn proc_new(source: &SourceFile, dispatch: Node<'_>) -> bool {
    call_method_name(source, dispatch) == Some(b"new")
        && call_receiver(dispatch).is_some_and(|r| {
            r.kind() == "constant" && node_bytes(source, r) == b"Proc"
        })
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
