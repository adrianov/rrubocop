//! Performance/RedundantMatch — `=~` when the `MatchData` of `match` is unused.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::node_facts::value_used;
use super::util::{Hit, binary_op, block_of, dot, emit_opt, plain_string};

pub struct RedundantMatch;

const MSG: &str = "Use `=~` in places where the `MatchData` returned by `#match` will not be used.";
const HIGHER_PRECEDENCE: &[&[u8]] =
    &[b"|", b"^", b"&", b"+", b"-", b"*", b"/", b"%", b"**", b">", b">=", b"<", b"<=", b"<<", b">>"];
const CONDITIONAL_PARENTS: &[&str] = &[
    "if",
    "unless",
    "elsif",
    "conditional",
    "if_modifier",
    "unless_modifier",
    "while",
    "until",
    "while_modifier",
    "until_modifier",
    "case",
];

fn literal(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "regex" || plain_string(source, node).is_some()
}

fn match_operands<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let recv = call_receiver(node)?;
    let [arg] = argument_nodes(node)[..] else {
        return None;
    };
    let ok = dot(source, node) == "." && (literal(source, recv) || literal(source, arg));
    ok.then_some((recv, arg))
}

/// `only_truthiness_matters?`: the call is the condition of an `if`/`while`/`case`.
fn truthiness_only(node: Node<'_>) -> bool {
    let Some(parent) = node.parent().filter(|p| CONDITIONAL_PARENTS.contains(&p.kind())) else {
        return false;
    };
    ["condition", "value"]
        .iter()
        .any(|f| parent.child_by_field_name(f).is_some_and(|c| c.id() == node.id()))
}

fn needs_parens(source: &SourceFile, arg: Node<'_>) -> bool {
    let unparenthesized = |args: Option<Node<'_>>| {
        args.is_some_and(|a| node_bytes(source, a).first() != Some(&b'('))
    };
    match arg.kind() {
        "conditional" | "range" | "element_reference" => true,
        "binary" => !binary_op(source, arg).is_some_and(|op| HIGHER_PRECEDENCE.contains(&op)),
        "call" => unparenthesized(arg.child_by_field_name("arguments")),
        "yield" => unparenthesized(arg.named_child(0)),
        _ => false,
    }
}

fn replacement(source: &SourceFile, recv: Node<'_>, arg: Node<'_>) -> String {
    let text = node_text(source, arg);
    let arg = if needs_parens(source, arg) { format!("({text})") } else { text };
    format!("{} =~ {arg}", node_text(source, recv))
}

/// Not a block call, and the `MatchData` is unused (or only truthiness matters).
fn applicable(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"match")
        && block_of(node).is_none()
        && (truthiness_only(node) || !value_used(node))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let (recv, arg) = match_operands(source, node)?;
    applicable(source, node).then_some(())?;
    let hit = Hit::node(node, MSG.to_string());
    let regex = recv.kind() == "regex" || arg.kind() == "regex";
    Some(if regex { hit.edit(node.start_byte(), node.end_byte(), replacement(source, recv, arg)) } else { hit })
}

impl Cop for RedundantMatch {
    fn name(&self) -> &'static str {
        "Performance/RedundantMatch"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"match"]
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
    crate::cop_fixture_tests!(RedundantMatch, "cops/performance/redundant_match");
}
