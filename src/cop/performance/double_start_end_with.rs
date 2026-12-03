//! Performance/DoubleStartEndWith — one `start_with?(a, b)` instead of two calls joined by `||`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::node_facts::pure;
use super::util::{Hit, binary_op, dot, emit_opt, is_call};

pub struct DoubleStartEndWith;

/// A `recv.start_with?(args)` call (optionally negated with `!`).
struct Call<'a> {
    call: Node<'a>,
    recv: Node<'a>,
    method: &'a [u8],
    args: Vec<Node<'a>>,
    bang: bool,
}

/// Operand of `!call` / `not call` and whether it was spelled `!`.
fn negated_operand<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, bool)> {
    let text = node_bytes(source, node.child_by_field_name("operator")?);
    let valid = node.kind() == "unary" && matches!(text, b"!" | b"not");
    valid.then(|| node.child_by_field_name("operand").map(|o| (o, text == b"!")))?
}

fn matched_call<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    negated: bool,
    methods: &[&[u8]],
) -> Option<Call<'a>> {
    let (call, bang) = if negated { negated_operand(source, node)? } else { (node, false) };
    let method = call_method_name(source, call).filter(|m| methods.contains(m))?;
    is_call(call).then_some(())?;
    Some(Call {
        call,
        recv: call_receiver(call)?,
        method,
        args: argument_nodes(call),
        bang,
    })
}

fn same_call(source: &SourceFile, first: &Call<'_>, second: &Call<'_>) -> bool {
    first.method == second.method
        && node_bytes(source, first.recv) == node_bytes(source, second.recv)
}

fn combined_args(source: &SourceFile, first: &Call<'_>, second: &Call<'_>) -> String {
    first
        .args
        .iter()
        .chain(&second.args)
        .map(|a| node_text(source, *a))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The two calls joined by `||` (or negated calls joined by `&&`).
fn pair<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    methods: &[&[u8]],
) -> Option<(Call<'a>, Call<'a>)> {
    let negated = match binary_op(source, node)? {
        b"||" | b"or" => false,
        b"&&" | b"and" => true,
        _ => return None,
    };
    let left = matched_call(source, node.child_by_field_name("left")?, negated, methods)?;
    let right = matched_call(source, node.child_by_field_name("right")?, negated, methods)?;
    Some((left, right))
}

fn mergeable(source: &SourceFile, first: &Call<'_>, second: &Call<'_>) -> bool {
    !first.args.is_empty()
        && !second.args.is_empty()
        && same_call(source, first, second)
        && second.args.iter().all(|a| pure(source, *a))
}

fn merged(source: &SourceFile, node: Node<'_>, first: &Call<'_>, second: &Call<'_>) -> Hit {
    let combined = combined_args(source, first, second);
    let bang = if first.bang { "!" } else { "" };
    let method = String::from_utf8_lossy(first.method);
    let recv = node_text(source, first.recv);
    let preferred = format!("{bang}{recv}{}{method}({combined})", dot(source, first.call));
    let msg = format!("Use `{preferred}` instead of `{}`.", node_text(source, node));
    let (from, to) = (first.args[0].start_byte(), second.args.last().map_or(0, |a| a.end_byte()));
    Hit::node(node, msg).edit(from, to, combined)
}

fn offense(source: &SourceFile, node: Node<'_>, methods: &[&[u8]]) -> Option<Hit> {
    let (first, second) = pair(source, node, methods)?;
    mergeable(source, &first, &second).then(|| merged(source, node, &first, &second))
}

impl Cop for DoubleStartEndWith {
    fn name(&self) -> &'static str {
        "Performance/DoubleStartEndWith"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let methods: &[&[u8]] = if config.get_bool("IncludeActiveSupportAliases", false) {
            &[b"start_with?", b"starts_with?", b"end_with?", b"ends_with?"]
        } else {
            &[b"start_with?", b"end_with?"]
        };
        emit_opt(self, source, offense(source, node, methods), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DoubleStartEndWith, "cops/performance/double_start_end_with");
}
