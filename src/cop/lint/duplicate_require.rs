//! Lint/DuplicateRequire — repeated `require` / `require_relative` of the same path.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/duplicate_require.rb

use std::collections::HashSet;

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, is_const_named, node_bytes};
use crate::parse::codemap::CodeMap;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/DuplicateRequire.
pub struct DuplicateRequire;

fn is_require_call(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    if node.kind() != "call" {
        return None;
    }
    let meth = node.child_by_field_name("method")?;
    let name = match std::str::from_utf8(node_bytes(source, meth)) {
        Ok(n) => n,
        Err(_) => return None,
    };
    let method: &'static str = if name == "require" {
        "require"
    } else if name == "require_relative" {
        "require_relative"
    } else {
        return None;
    };
    if let Some(recv) = node.child_by_field_name("receiver") {
        if !is_const_named(source, recv, b"Kernel") {
            return None;
        }
    }
    if argument_nodes(node).len() != 1 {
        return None;
    }
    Some(method)
}

impl Cop for DuplicateRequire {
    fn name(&self) -> &'static str {
        "Lint/DuplicateRequire"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn uses_source_phase(&self) -> bool {
        true
    }

    fn check_source(
        &self,
        source: &SourceFile,
        tree: &tree_sitter::Tree,
        _code_map: &CodeMap,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
    let mut seen: HashSet<(usize, &'static str, Vec<u8>)> = HashSet::new();
        walk_requires(self, source, tree.root_node(), &mut seen, diagnostics, corrections.as_deref_mut());
    }
}

fn walk_requires<'a>(
    cop: &DuplicateRequire,
    source: &SourceFile,
    node: Node<'a>,
    seen: &mut HashSet<(usize, &'static str, Vec<u8>)>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    if let Some(method) = is_require_call(source, node) {
        handle_require(cop, source, node, method, seen, diagnostics, corrections.as_deref_mut());
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        walk_requires(cop, source, child, seen, diagnostics, corrections.as_deref_mut());
    }
}

fn handle_require<'a>(
    cop: &DuplicateRequire,
    source: &SourceFile,
    node: Node<'a>,
    method: &'static str,
    seen: &mut HashSet<(usize, &'static str, Vec<u8>)>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let arg = argument_nodes(node)[0];
    let parent_key = node.parent().map(|p| p.id() as usize).unwrap_or(0);
    let key = (parent_key, method, node_bytes(source, arg).to_vec());
    if !seen.insert(key) {
        report(cop, source, node, method, diagnostics, corrections);
    }
}

fn report(
    cop: &DuplicateRequire,
    source: &SourceFile,
    node: Node<'_>,
    method: &str,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag =
        cop.diagnostic(source, line, col, format!("Duplicate `{method}` detected."));
    if let Some(corr) = corrections.as_deref_mut() {
        let start = source.line_start(line).unwrap_or(node.start_byte());
        let end = whole_line_end(source, node.end_byte());
        corr.push(Correction {
            start,
            end,
            replacement: String::new(),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// End offset of the node's line, including the trailing newline when present.
fn whole_line_end(source: &SourceFile, end: usize) -> usize {
    let bytes = source.as_bytes();
    match bytes[end..].iter().position(|&b| b == b'\n') {
        Some(i) => end + i + 1,
        None => bytes.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DuplicateRequire, "cops/lint/duplicate_require");
}
