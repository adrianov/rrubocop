//! Lint/UselessMethodDefinition — method that only delegates to `super`.
//!
//! Reference: rubocop 1.77.0 lib/rubocop/cop/lint/useless_method_definition.rb

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct UselessMethodDefinition;

const MSG: &str = "Useless method definition detected.";

const ACCESS_MODIFIERS: [&[u8]; 4] = [b"private", b"protected", b"public", b"module_function"];

/// Def body statements; comments filtered (a comment-only body is no body).
fn body_statements<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let Some(body) = node.child_by_field_name("body") else {
        return Vec::new();
    };
    let mut cur = body.walk();
    if body.kind() == "body_statement" {
        body.children(&mut cur)
            .filter(|c| c.kind() != "comment")
            .collect()
    } else {
        vec![body]
    }
}

fn parameters(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("parameters")
}

/// `restarg`, `optarg`, `kwoptarg` make `super` behave differently.
fn use_rest_or_optional_args(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(params) = parameters(node) else {
        return false;
    };
    let mut cur = params.walk();
    params.named_children(&mut cur).any(|c| match c.kind() {
        "splat_parameter" | "optional_parameter" => true,
        // `keyword_parameter` with a value child is `kwoptarg`; a bare `k:`
        // required keyword is not skipped.
        "keyword_parameter" => c.child_by_field_name("value").is_some(),
        _ => {
            let _ = source;
            false
        }
    })
}

/// `private def m …` is a non-bare access modifier (still reported); any other
/// parent call means the def is used as a value (skipped).
/// Nearest enclosing call/command when the def is an argument (the direct
/// parent is the `argument_list`).
/// Removal span: the whole call when the def is an access-modifier argument.
fn removal_span(source: &SourceFile, node: Node<'_>) -> (usize, usize) {
    match enclosing_call(node) {
        Some(parent)
            if matches!(parent.kind(), "call" | "command" | "command_call")
                && call_method_name(source, parent)
                    .is_some_and(|name| ACCESS_MODIFIERS.contains(&name)) =>
        {
            (parent.start_byte(), parent.end_byte())
        }
        _ => (node.start_byte(), node.end_byte()),
    }
}

fn report_useless_def(
    cop: &UselessMethodDefinition,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = node.end_byte() - node.start_byte();
    let (start, end) = removal_span(source, node);
    diag.correctable = true;
    diag.corrected = push_replace(&mut corrections, start, end, "", cop.name());
    diagnostics.push(diag);
}

fn enclosing_call(node: Node<'_>) -> Option<Node<'_>> {
    let parent = node.parent()?;
    if parent.kind() == "argument_list" {
        parent.parent()
    } else {
        Some(parent)
    }
}

fn def_used_as_value(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = enclosing_call(node) else {
        return false;
    };
    if !matches!(parent.kind(), "call" | "command" | "command_call") {
        return false;
    }
    call_method_name(source, parent)
        .is_none_or(|name| !ACCESS_MODIFIERS.contains(&name))
}

/// Body is only `super` (any signature) or `super(args…)`, with args matching
/// the definition. A `super do … end` body is a wrapped call: never useless.
fn delegating(source: &SourceFile, statements: &[Node<'_>], def_node: Node<'_>) -> bool {
    let [only] = statements else {
        return false;
    };
    match only.kind() {
        // Bare `super` delegates regardless of the definition's arguments.
        "super" => true,
        kind if matches!(kind, "call" | "command" | "command_call") => {
            let Some(method) = only.child_by_field_name("method") else {
                return false;
            };
            if node_bytes(source, method) != b"super" {
                return false;
            }
            if has_attached_block(*only) {
                return false;
            }
            let super_args = argument_list(source, *only);
            let def_args = parameters(def_node)
                .map(|params| param_texts(source, params))
                .unwrap_or_default();
            super_args == def_args
        }
        _ => false,
    }
}

/// `super(args) { … }` — a block child on the call.
fn has_attached_block(call: Node<'_>) -> bool {
    let mut cur = call.walk();
    call.children(&mut cur).any(|c| matches!(c.kind(), "block" | "do_block"))
}

fn argument_list(source: &SourceFile, node: Node<'_>) -> Vec<String> {
    let Some(args) = node.child_by_field_name("arguments") else {
        return Vec::new();
    };
    let mut cur = args.walk();
    args.named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .map(|c| node_bytes(source, c).to_vec())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .collect()
}

fn param_texts(source: &SourceFile, params: Node<'_>) -> Vec<String> {
    let mut cur = params.walk();
    params
        .named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .map(|c| String::from_utf8_lossy(node_bytes(source, c)).into_owned())
        .collect()
}

impl Cop for UselessMethodDefinition {
    fn name(&self) -> &'static str {
        "Lint/UselessMethodDefinition"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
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
        if use_rest_or_optional_args(source, node) || def_used_as_value(source, node) {
            return;
        }
        if !delegating(source, &body_statements(node), node) {
            return;
        }
        report_useless_def(self, source, node, diagnostics, corrections.as_deref_mut());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UselessMethodDefinition, "cops/lint/useless_method_definition");
}
