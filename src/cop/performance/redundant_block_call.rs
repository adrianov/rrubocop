//! Performance/RedundantBlockCall — `yield` instead of `block.call`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, call_safe_navigation};
use crate::cop::shared::{named_kids, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::node_facts::assigns_name;
use super::util::{Hit, block_of, emit};

pub struct RedundantBlockCall;

/// Name of the trailing `&block` parameter of a method.
fn block_arg<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let params = node.child_by_field_name("parameters")?;
    let last = *named_kids(params).last()?;
    let name = last.child_by_field_name("name").filter(|_| last.kind() == "block_parameter")?;
    Some(node_bytes(source, name))
}

fn is_ident(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    node.kind() == "identifier" && node_bytes(source, node) == name
}

/// The whole body is a block that re-declares the argument name.
fn shadowed(source: &SourceFile, body: Node<'_>, name: &[u8]) -> bool {
    let [only] = named_kids(body)[..] else {
        return false;
    };
    block_of(only)
        .and_then(|b| b.child_by_field_name("parameters"))
        .is_some_and(|p| named_kids(p).iter().any(|a| is_ident(source, *a, name)))
}

fn is_blockcall(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    // RuboCop matches `send`, not `csend` (`block&.call`).
    node.kind() == "call"
        && !call_safe_navigation(node)
        && call_method_name(source, node).is_none_or(|m| m == b"call")
        && call_receiver(node).is_some_and(|r| is_ident(source, r, name))
}

fn walk_calls<'a>(source: &SourceFile, node: Node<'a>, name: &[u8], out: &mut Vec<Node<'a>>, assigned: &mut bool) {
    *assigned |= is_ident(source, node, name) && assigns_name(node);
    if is_blockcall(source, node, name) {
        out.push(node);
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        walk_calls(source, child, name, out, assigned);
    }
}

fn passes_block(call: Node<'_>) -> bool {
    argument_nodes(call).iter().any(|a| a.kind() == "block_argument")
}

fn calls<'a>(source: &SourceFile, body: Node<'a>, name: &[u8]) -> Vec<Node<'a>> {
    let mut out = Vec::new();
    let mut assigned = false;
    walk_calls(source, body, name, &mut out, &mut assigned);
    if assigned || out.iter().any(|c| passes_block(*c)) || shadowed(source, body, name) {
        out.clear();
    }
    out
}

fn parenthesized(source: &SourceFile, call: Node<'_>) -> bool {
    call.child_by_field_name("arguments")
        .is_some_and(|a| node_bytes(source, a).first() == Some(&b'('))
}

fn yield_source(source: &SourceFile, call: Node<'_>) -> String {
    let args = argument_nodes(call);
    if args.is_empty() {
        return "yield".to_string();
    }
    let list = args.iter().map(|a| node_text(source, *a)).collect::<Vec<_>>().join(", ");
    if parenthesized(source, call) { format!("yield({list})") } else { format!("yield {list}") }
}

fn call_hit(source: &SourceFile, call: Node<'_>, name: &[u8]) -> Hit {
    let msg = format!("Use `yield` instead of `{}.call`.", String::from_utf8_lossy(name));
    Hit::node(call, msg).edit(call.start_byte(), call.end_byte(), yield_source(source, call))
}

fn hits(source: &SourceFile, node: Node<'_>) -> Vec<Hit> {
    let (Some(name), Some(body)) = (block_arg(source, node), node.child_by_field_name("body")) else {
        return Vec::new();
    };
    calls(source, body, name)
        .into_iter()
        .filter(|c| block_of(*c).is_none())
        .map(|call| call_hit(source, call, name))
        .collect()
}

impl Cop for RedundantBlockCall {
    fn name(&self) -> &'static str {
        "Performance/RedundantBlockCall"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method", "singleton_method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        for hit in hits(source, node) {
            emit(self, source, hit, diagnostics, &mut corrections);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantBlockCall, "cops/performance/redundant_block_call");
}
