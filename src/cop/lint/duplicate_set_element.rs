//! Lint/DuplicateSetElement — duplicate elements in `Set` / `SortedSet`.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/duplicate_set_element.rb

use std::collections::HashSet;

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/DuplicateSetElement.
pub struct DuplicateSetElement;

/// Kinds RuboCop considers stable enough to compare (`literal?`, const, variable).
fn comparable_kind(kind: &str) -> bool {
    matches!(
        kind,
        "string"
            | "bare_string"
            | "character"
            | "simple_symbol"
            | "symbol"
            | "delimited_symbol"
            | "bare_symbol"
            | "integer"
            | "float"
            | "true"
            | "false"
            | "nil"
            | "regexp"
            | "range"
            | "array"
            | "hash"
            | "constant"
            | "scope_resolution"
            | "identifier"
            | "instance_variable"
            | "class_variable"
            | "global_variable"
    )
}

fn class_const(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    match node.kind() {
        "constant" => node_bytes(source, node) == name,
        "scope_resolution" => node
            .child_by_field_name("name")
            .map(|n| node_bytes(source, n) == name)
            .unwrap_or(false),
        _ => false,
    }
}

/// Set class a receiver constant names, if any.
fn set_class_name(source: &SourceFile, recv: Node<'_>) -> Option<&'static str> {
    if class_const(source, recv, b"SortedSet") {
        Some("SortedSet")
    } else if class_const(source, recv, b"Set") {
        Some("Set")
    } else {
        None
    }
}

/// Named children minus separators (`,`).
fn element_list(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).filter(|c| c.kind() != ",").collect()
}

/// (elements, class_name) when the node builds a Set from literals.
fn set_elements<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Vec<Node<'a>>, String)> {
    match node.kind() {
        "element_reference" => element_reference_elements(source, node),
        "call" => call_elements(source, node),
        _ => None,
    }
}

fn element_reference_elements<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Vec<Node<'a>>, String)> {
    let recv = node.child_by_field_name("object")?;
    let mut cur = node.walk();
    let elements: Vec<Node<'_>> = node
        .named_children(&mut cur)
        .filter(|c| c.id() != recv.id())
        .collect();
    Some((elements, set_class_name(source, recv)?.to_string()))
}

fn call_elements<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Vec<Node<'a>>, String)> {
    let meth = call_method_name(source, node)?;
    match meth {
        b"new" => new_elements(source, node),
        b"to_set" => {
            let recv = call_receiver(node)?;
            (recv.kind() == "array").then(|| (element_list(recv), "Set".to_string()))
        }
        _ => None,
    }
}

fn new_elements<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Vec<Node<'a>>, String)> {
    let recv = call_receiver(node)?;
    let class = set_class_name(source, recv)?;
    let arr = crate::cop::shared::argument_nodes(node).first().copied()?;
    (arr.kind() == "array").then(|| (element_list(arr), class.to_string()))
}

impl Cop for DuplicateSetElement {
    fn name(&self) -> &'static str {
        "Lint/DuplicateSetElement"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false // Enabled: pending
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "element_reference"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"new", b"to_set"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((elements, class)) = set_elements(source, node) else {
            return;
        };
        let mut seen: HashSet<Vec<u8>> = HashSet::new();
        let mut prev: Option<Node<'_>> = None;
        for el in elements {
            if !comparable_kind(el.kind()) {
                continue;
            }
            if !seen.insert(node_bytes(source, el).to_vec()) {
                report(
                    self,
                    source,
                    prev.unwrap_or(el),
                    el,
                    &class,
                    diagnostics,
                    corrections.as_deref_mut(),
                );
            }
            prev = Some(el);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn report(
    cop: &DuplicateSetElement,
    source: &SourceFile,
    prev: Node<'_>,
    el: Node<'_>,
    class: &str,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(el.start_byte());
    let mut diag = cop
        .diagnostic(source, line, col, format!("Remove the duplicate element in {class}."));
    if let Some(corr) = corrections.as_deref_mut() {
        corr.push(Correction {
            start: prev.end_byte(),
            end: el.end_byte(),
            replacement: String::new(),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DuplicateSetElement, "cops/lint/duplicate_set_element");
}
