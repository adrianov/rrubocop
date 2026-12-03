//! Rails/Presence — prefer `a.presence` / `a.presence || b` over ternaries.

mod parts;

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::node_text;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use parts::{if_parts, present_or_blank, recv_chain_end, same_source};

pub struct Presence;

fn prefer_for(
    source: &SourceFile,
    recv: Node<'_>,
    when_recv: Node<'_>,
    when_other: Node<'_>,
) -> Option<String> {
    if when_other.kind() == "nil" {
        return recv_chain_end(source, recv, when_recv);
    }
    if same_source(source, recv, when_recv) {
        return Some(format!(
            "{}.presence || {}",
            node_text(source, recv),
            node_text(source, when_other)
        ));
    }
    recv_chain_end(source, recv, when_recv).filter(|_| when_other.kind() == "nil")
}

fn branches<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    let (cond, then_n, else_n) = if_parts(node)?;
    let else_n = else_n?;
    let (recv, blank_style) = present_or_blank(source, cond)?;
    let (when_recv, when_other) = if blank_style {
        (else_n, then_n)
    } else {
        (then_n, else_n)
    };
    Some((recv, when_recv, when_other))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let (recv, when_recv, when_other) = branches(source, node)?;
    let prefer = prefer_for(source, recv, when_recv, when_other)?;
    Some(
        Hit::node(
            node,
            format!("Use `{prefer}` instead of `{}`.", node_text(source, node)),
        )
        .edit(node.start_byte(), node.end_byte(), prefer),
    )
}

impl Cop for Presence {
    fn name(&self) -> &'static str {
        "Rails/Presence"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "ternary", "conditional"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Presence, "cops/rails/presence");
}
