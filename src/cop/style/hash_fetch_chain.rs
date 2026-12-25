//! Style/HashFetchChain — chained `fetch(x, nil)` calls → `dig(...)`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, method_node, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct HashFetchChain;

fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

fn is_fetch(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command" | "command_call")
        && call_method_name(source, node) == Some(b"fetch")
}

fn is_nil_literal(node: Node<'_>) -> bool {
    node.kind() == "nil"
}

fn hash_new_call(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command" | "command_call")
        && call_method_name(source, node) == Some(b"new")
        && argument_nodes(node).is_empty()
        && call_receiver(node).is_some_and(|r| is_const_named(source, r, b"Hash"))
}

/// Reference `diggable?`: `fetch(key, nil | {} | Hash.new)` with exactly 2 args.
fn diggable<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if !is_fetch(source, node) {
        return None;
    }
    let args = argument_nodes(node);
    if args.len() != 2 {
        return None;
    }
    let default = args[1];
    if is_nil_literal(default)
        || default.kind() == "hash"
        || hash_new_call(source, default)
    {
        Some(args[0])
    } else {
        None
    }
}

/// Skip nodes that are themselves the receiver of an outer `fetch` chain link.
fn is_chain_link(source: &SourceFile, node: Node<'_>) -> bool {
    node.parent().is_some_and(|parent| {
        is_fetch(source, parent)
            && parent
                .child_by_field_name("receiver")
                .is_some_and(|r| r.id() == node.id())
    })
}

/// Reference `last_fetch_non_nil?`: the outermost `fetch` needs a nil default.
fn last_fetch_non_nil(source: &SourceFile, node: Node<'_>) -> bool {
    if !is_fetch(source, node) {
        return false;
    }
    let args = argument_nodes(node);
    match args.last() {
        Some(last) => !is_nil_literal(*last),
        None => true,
    }
}

/// Deepest chain node + all keys innermost-last (reference `inspect_chain`).
fn inspect_chain<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> (Option<Node<'a>>, Vec<Node<'a>>) {
    let mut arguments: Vec<Node<'a>> = Vec::new();
    let mut last_replaceable = None;
    let mut current = node;
    while let Some(key) = diggable(source, current) {
        arguments.insert(0, key);
        last_replaceable = Some(current);
        match call_receiver(current) {
            Some(recv) => current = recv,
            None => break,
        }
    }
    (last_replaceable, arguments)
}

impl Cop for HashFetchChain {
    fn name(&self) -> &'static str {
        "Style/HashFetchChain"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"fetch"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        // Reference minimum_target_ruby_version 2.3; assume current Ruby unless set.
        if config.get_f64("TargetRubyVersion", 4.0) < 2.3 {
            return;
        }
        if !is_fetch(source, node) || is_chain_link(source, node) {
            return;
        }
        if last_fetch_non_nil(source, node) {
            return;
        }
        let (Some(last_replaceable), arguments) = inspect_chain(source, node) else {
            return;
        };
        if arguments.len() <= 1 {
            return;
        }
        let Some(start_sel) = method_node(last_replaceable) else {
            return;
        };
        report(self, source, node, start_sel, &arguments, corrections, diagnostics);
    }
}

/// Diagnostic + `dig(...)` replacement for the fetch chain.
fn report(
    cop: &HashFetchChain,
    source: &SourceFile,
    node: Node<'_>,
    start_sel: Node<'_>,
    arguments: &[Node<'_>],
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let replacement = format!("dig({})", dig_keys(source, arguments));
    let message = format!("Use `{replacement}` instead.");
    let (line, col) = source.offset_to_line_col(start_sel.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message);
    if push_replace(
        &mut corrections,
        start_sel.start_byte(),
        node.end_byte(),
        replacement,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// `k1, k2` source of the fetch arguments.
fn dig_keys(source: &SourceFile, arguments: &[Node<'_>]) -> String {
    arguments
        .iter()
        .map(|a| text(source, *a))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HashFetchChain, "cops/style/hash_fetch_chain");
}
