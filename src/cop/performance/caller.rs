//! Performance/Caller — `caller(n..n).first` instead of `caller[n]` / `caller.first`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{Hit, emit_opt};

pub struct Caller;

fn int_value(source: &SourceFile, node: Node<'_>) -> Option<i64> {
    (node.kind() == "integer")
        .then(|| node_text(source, node).replace('_', "").parse().ok())
        .flatten()
}

/// `caller`, `caller(int)` and the `caller_locations` twins: (name, start index).
fn slow_caller<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<(&'a [u8], i64)> {
    let name = match node.kind() {
        "identifier" => node_bytes(source, node),
        "call" if call_receiver(node).is_none() => call_method_name(source, node)?,
        _ => return None,
    };
    if !matches!(name, b"caller" | b"caller_locations") {
        return None;
    }
    match argument_nodes(node).as_slice() {
        [] => Some((name, 1)),
        [arg] => Some((name, int_value(source, *arg)?)),
        _ => None,
    }
}

/// The receiver and extra offset of `caller[n]` / `caller.first`.
fn indexed<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, i64)> {
    if node.kind() == "element_reference" {
        return indexed_ref(source, node);
    }
    let first = call_method_name(source, node) == Some(b"first") && argument_nodes(node).is_empty();
    first.then(|| call_receiver(node).map(|r| (r, 0)))?
}

fn indexed_ref<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, i64)> {
    let args = argument_nodes_of_index(node);
    let [arg] = args.as_slice() else { return None };
    Some((node.child_by_field_name("object")?, int_value(source, *arg)?))
}

fn preferred(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let (recv, index) = indexed(source, node)?;
    let (name, base) = slow_caller(source, recv)?;
    let n = base + index;
    Some(format!("{}({n}..{n}).first", String::from_utf8_lossy(name)))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let good = preferred(source, node)?;
    let msg = format!("Use `{good}` instead of `{}`.", node_text(source, node));
    Some(Hit::node(node, msg).edit(node.start_byte(), node.end_byte(), good))
}

fn argument_nodes_of_index(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    let object = node.child_by_field_name("object").map(|o| o.id());
    node.named_children(&mut cur)
        .filter(|c| Some(c.id()) != object && c.kind() != "block")
        .collect()
}

impl Cop for Caller {
    fn name(&self) -> &'static str {
        "Performance/Caller"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "element_reference"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"first"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(self, source, offense(source, node), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Caller, "cops/performance/caller");
}
