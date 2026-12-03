//! Rails/FindBy — prefer `find_by` over `where(...).take` / `.first`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_bytes,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct FindBy;

fn call_dot<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a str {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find_map(|c| {
            let b = node_bytes(source, c);
            (*b == *b"." || *b == *b"&.").then(|| std::str::from_utf8(b).unwrap_or("."))
        })
        .unwrap_or(".")
}

fn where_recv<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let recv = call_receiver(node)?;
    if !matches!(recv.kind(), "call" | "command" | "command_call") {
        return None;
    }
    if call_method_name(source, recv) != Some(b"where") {
        return None;
    }
    // RuboCop: reject `where` with a block.
    if recv.child_by_field_name("block").is_some() {
        return None;
    }
    Some(recv)
}

fn ignore_where_first(config: &CopConfig) -> bool {
    config
        .options
        .get("IgnoreWhereFirst")
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

fn candidate<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<(Node<'a>, Node<'a>, &'a [u8])> {
    let method = call_method_name(source, node)?;
    if !matches!(method, b"take" | b"first") || !argument_nodes(node).is_empty() {
        return None;
    }
    if method == b"first" && ignore_where_first(config) {
        return None;
    }
    let where_meth = method_node(where_recv(source, node)?)?;
    Some((where_meth, method_node(node).unwrap_or(node), method))
}

fn take_edits(where_meth: Node<'_>, end_meth: Node<'_>) -> Hit {
    Hit::new(
        where_meth.start_byte(),
        end_meth.end_byte(),
        String::new(),
    )
    .edit(where_meth.start_byte(), where_meth.end_byte(), "find_by")
    .edit(
        where_meth.parent().unwrap_or(where_meth).end_byte(),
        end_meth.end_byte(),
        "",
    )
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    let (where_meth, end_meth, method) = candidate(source, node, config)?;
    let method_s = std::str::from_utf8(method).unwrap_or("take");
    let msg = format!("Use `find_by` instead of `where{}{method_s}`.", call_dot(source, node));
    let mut hit = Hit::new(where_meth.start_byte(), end_meth.end_byte(), msg);
    if method == b"take" {
        hit.edits = take_edits(where_meth, end_meth).edits;
    }
    Some(hit)
}

impl Cop for FindBy {
    fn name(&self) -> &'static str {
        "Rails/FindBy"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"take", b"first"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node, config),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FindBy, "cops/rails/find_by");
}
