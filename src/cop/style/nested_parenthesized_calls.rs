//! Style/NestedParenthesizedCalls — parenthesize nested bare calls.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_text};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct NestedParenthesizedCalls;

const MSG: &str = "Add parentheses to nested method call `%<source>s`.";

const DEFAULT_ALLOWED: &[&str] = &[
    "be",
    "be_a",
    "be_an",
    "be_between",
    "be_falsey",
    "be_kind_of",
    "be_instance_of",
    "be_truthy",
    "be_within",
    "eq",
    "eql",
    "end_with",
    "include",
    "match",
    "raise_error",
    "respond_to",
    "start_with",
];

impl Cop for NestedParenthesizedCalls {
    fn name(&self) -> &'static str {
        "Style/NestedParenthesizedCalls"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if allowed_omission(source, node, config) {
            return;
        }
        let Some(_outer) = parenthesized_outer(node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            MSG.replace("%<source>s", &node_text(source, node)),
        ));
    }
}

fn allowed_omission(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    !has_bare_args(source, node)
        || is_setter(source, node)
        || is_operator(source, node)
        || allowed_method(source, node, config)
}

fn has_bare_args(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(args) = node.child_by_field_name("arguments") else {
        return false;
    };
    if argument_nodes(node).is_empty() {
        return false;
    }
    source.as_bytes().get(args.start_byte()) != Some(&b'(')
}

fn parenthesized_outer(node: Node<'_>) -> Option<Node<'_>> {
    let list = node.parent().filter(|p| p.kind() == "argument_list")?;
    let outer = list.parent()?;
    if !matches!(outer.kind(), "call" | "command" | "command_call") {
        return None;
    }
    (source_starts_paren(list)).then_some(outer)
}

fn source_starts_paren(list: Node<'_>) -> bool {
    let mut cur = list.walk();
    list.children(&mut cur).next().is_some_and(|c| c.kind() == "(")
}

fn is_setter(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(name) = call_method_name(source, node) else {
        return false;
    };
    name.ends_with(b"=")
        && !matches!(
            name,
            b"==" | b"!=" | b"<=" | b">=" | b"===" | b"=~" | b"!~" | b"<=>"
        )
}

fn is_operator(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(name) = call_method_name(source, node) else {
        return false;
    };
    !name.iter().any(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'!' || *b == b'?' || *b == b'=')
        || matches!(name, b"[]" | b"[]=")
}

fn allowed_method(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    let Some(outer) = parenthesized_outer(node) else {
        return false;
    };
    if argument_nodes(outer).len() != 1 || argument_nodes(node).len() != 1 {
        return false;
    }
    let Some(name) = call_method_name(source, node) else {
        return false;
    };
    let name = std::str::from_utf8(name).unwrap_or("");
    method_allowed(config, name)
}

fn method_allowed(config: &CopConfig, name: &str) -> bool {
    match config.options.get("AllowedMethods") {
        Some(v) => v
            .as_sequence()
            .is_some_and(|items| items.iter().any(|i| i.as_str() == Some(name))),
        None => DEFAULT_ALLOWED.contains(&name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NestedParenthesizedCalls, "cops/style/nested_parenthesized_calls");
}
