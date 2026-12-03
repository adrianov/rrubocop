//! Rails/Pick — prefer `pick` over `pluck(...).first`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_bytes, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct Pick;

fn rails_ok(config: &CopConfig) -> bool {
    config.get_f64("TargetRailsVersion", 6.0) >= 6.0
}

fn call_dot<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a str {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find_map(|c| {
            let b = node_bytes(source, c);
            (*b == *b"." || *b == *b"&.").then(|| std::str::from_utf8(b).unwrap_or("."))
        })
        .unwrap_or(".")
}

fn pluck_args(source: &SourceFile, pluck: Node<'_>) -> String {
    argument_nodes(pluck)
        .into_iter()
        .map(|a| node_text(source, a))
        .collect::<Vec<_>>()
        .join(", ")
}

fn pluck_recv<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node) != Some(b"first") || !argument_nodes(node).is_empty() {
        return None;
    }
    let recv = call_receiver(node)?;
    matches!(recv.kind(), "call" | "command" | "command_call")
        .then_some(recv)
        .filter(|r| call_method_name(source, *r) == Some(b"pluck"))
}

fn pluck_first<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, Node<'a>, String)> {
    let recv = pluck_recv(source, node)?;
    Some((
        method_node(recv)?,
        method_node(node)?,
        recv,
        pluck_args(source, recv),
    ))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let (pluck_meth, first_meth, pluck_call, args) = pluck_first(source, node)?;
    let current = format!("pluck({args}){}first", call_dot(source, node));
    Some(
        Hit::new(
            pluck_meth.start_byte(),
            first_meth.end_byte(),
            format!("Prefer `pick({args})` over `{current}`."),
        )
        .edit(pluck_meth.start_byte(), pluck_meth.end_byte(), "pick")
        .edit(pluck_call.end_byte(), first_meth.end_byte(), ""),
    )
}

impl Cop for Pick {
    fn name(&self) -> &'static str {
        "Rails/Pick"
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
        &[b"first"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !rails_ok(config) {
            return;
        }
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
    crate::cop_fixture_tests!(Pick, "cops/rails/pick");
}
