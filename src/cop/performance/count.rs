//! Performance/Count — `count` with a block instead of `select...count`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node};
use crate::cop::shared::{named_kids, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{Hit, block_of, emit_opt, in_block, is_call};

pub struct Count;

const SELECTORS: &[&[u8]] = &[b"select", b"filter", b"find_all", b"reject"];
const COUNTERS: &[&[u8]] = &[b"count", b"length", b"size"];

/// The `select`-like receiver of a no-argument counter call.
fn counted_call<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if !COUNTERS.contains(&call_method_name(source, node)?) || !argument_nodes(node).is_empty() {
        return None;
    }
    let recv = call_receiver(node).filter(|r| is_call(*r))?;
    SELECTORS.contains(&call_method_name(source, recv)?).then_some(recv)
}

/// The `select`-like call feeding a counter, if the shape is correctable.
fn selector_call<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let recv = counted_call(source, node)?;
    let args = argument_nodes(recv);
    match block_of(recv) {
        Some(block) => (args.is_empty() && has_body(block)).then_some(recv),
        None => matches!(args.as_slice(), [a] if a.kind() == "block_argument").then_some(recv),
    }
}

fn has_body(block: Node<'_>) -> bool {
    block
        .child_by_field_name("body")
        .is_some_and(|b| !named_kids(b).is_empty())
}

/// Start of the whitespace run that ends right before `dot`.
fn blank_start(bytes: &[u8], dot: usize) -> usize {
    (0..dot)
        .rev()
        .take_while(|&i| bytes[i].is_ascii_whitespace())
        .last()
        .unwrap_or(dot)
}

fn remove_range(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize)> {
    let op = node.child_by_field_name("operator")?;
    Some((blank_start(source.as_bytes(), op.start_byte()), node.end_byte()))
}

type Edit = (usize, usize, String);

fn negate_block(source: &SourceFile, block: Node<'_>) -> Option<Edit> {
    let last = *named_kids(block.child_by_field_name("body")?).last()?;
    let text = format!("!({})", node_text(source, last));
    Some((last.start_byte(), last.end_byte(), text))
}

fn negate_pass(source: &SourceFile, inner: Node<'_>) -> Option<Edit> {
    let args = inner.child_by_field_name("arguments")?;
    let value = named_kids(args).first()?.named_child(0)?;
    let text = match value.kind() {
        "simple_symbol" => format!(" {{ |element| !element.{} }}", &node_text(source, value)[1..]),
        _ => format!(" {{ !{}.call }}", node_text(source, value)),
    };
    (node_bytes(source, args).first() == Some(&b'(')).then_some((args.start_byte(), args.end_byte(), text))
}

fn negate(source: &SourceFile, inner: Node<'_>) -> Option<Edit> {
    match block_of(inner) {
        Some(block) => negate_block(source, block),
        None => negate_pass(source, inner),
    }
}

/// `select...count` rewrite: drop the counter, call `count`, negate `reject`.
fn fix(source: &SourceFile, node: Node<'_>, inner: Node<'_>, sel: Node<'_>, hit: Hit) -> Hit {
    let Some((start, end)) = remove_range(source, node) else {
        return hit;
    };
    let hit = hit.edit(start, end, "").edit(sel.start_byte(), sel.end_byte(), "count");
    match negate(source, inner).filter(|_| node_text(source, sel) == "reject") {
        Some((s, e, text)) => hit.edit(s, e, text),
        None => hit,
    }
}

fn message(source: &SourceFile, node: Node<'_>, sel: Node<'_>) -> Option<String> {
    let counter = String::from_utf8_lossy(call_method_name(source, node)?);
    Some(format!("Use `count` instead of `{}...{counter}`.", node_text(source, sel)))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let inner = selector_call(source, node).filter(|_| !in_block(node))?;
    let sel = method_node(inner)?;
    let msg = message(source, node, sel)?;
    Some(fix(source, node, inner, sel, Hit::new(sel.start_byte(), node.end_byte(), msg)))
}

impl Cop for Count {
    fn name(&self) -> &'static str {
        "Performance/Count"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"count", b"length", b"size"]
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
    crate::cop_fixture_tests!(Count, "cops/performance/count");
}
