//! Performance/StringInclude — `include?` instead of a literal-only regexp match.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::regex_meta::{
    deterministic_regex, interpret_string_escapes, literal_regex_body, to_string_literal,
};
use super::util::{binary_op, dot, emit_opt, Hit};

pub struct StringInclude;

fn literal_body(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let body = literal_regex_body(source, node)?;
    deterministic_regex(&body).then(|| interpret_string_escapes(&body))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let (recv, re, negation) = match_parts(source, node)?;
    let lit = literal_body(source, re)?;
    let bang = if negation { "!" } else { "" };
    let msg =
        format!("Use `{bang}String#include?` instead of a regex match with literal-only pattern.");
    let replacement = format!(
        "{bang}{}{}include?({})",
        node_text(source, recv),
        if node.kind() == "binary" {
            "."
        } else {
            dot(source, node)
        },
        to_string_literal(&lit)
    );
    Some(Hit::node(node, msg).edit(node.start_byte(), node.end_byte(), replacement))
}

fn binary_parts<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>, bool)> {
    let op = binary_op(source, node)?;
    matches!(op, b"=~" | b"!~").then_some(())?;
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    if right.kind() == "regex" {
        Some((left, right, op == b"!~"))
    } else if left.kind() == "regex" {
        Some((right, left, op == b"!~"))
    } else {
        None
    }
}

fn call_parts<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>, bool)> {
    let method = call_method_name(source, node)?;
    matches!(method, b"match" | b"match?" | b"=~" | b"!~" | b"===").then_some(())?;
    regex_sides(call_receiver(node)?, sole_arg(node)?, method)
}

fn sole_arg(node: Node<'_>) -> Option<Node<'_>> {
    let args = argument_nodes(node);
    match args.as_slice() {
        [arg] => Some(*arg),
        _ => None,
    }
}

fn regex_sides<'a>(recv: Node<'a>, arg: Node<'a>, method: &[u8]) -> Option<(Node<'a>, Node<'a>, bool)> {
    if arg.kind() == "regex" {
        Some((recv, arg, method == b"!~"))
    } else if recv.kind() == "regex" && matches!(method, b"match" | b"match?" | b"===" | b"=~") {
        Some((arg, recv, false))
    } else {
        None
    }
}

fn match_parts<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>, bool)> {
    if node.kind() == "binary" {
        binary_parts(source, node)
    } else {
        call_parts(source, node)
    }
}

impl Cop for StringInclude {
    fn name(&self) -> &'static str {
        "Performance/StringInclude"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "binary"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"match", b"match?", b"=~", b"!~", b"==="]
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
    crate::cop_fixture_tests!(StringInclude, "cops/performance/string_include");
}
