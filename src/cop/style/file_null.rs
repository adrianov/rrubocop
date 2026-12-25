//! Style/FileNull — use `File::NULL` instead of hardcoded null device strings.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/file_null.rb

use tree_sitter::Node;

use crate::cop::shared::{for_each_descendant, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct FileNull;

/// Plain string content (no interpolation), or None.
fn plain_content<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<String> {
    if node.kind() != "string" {
        return None;
    }
    let mut content = Vec::new();
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        match child.kind() {
            "string_content" => content.extend_from_slice(node_bytes(source, child)),
            "interpolation" => return None,
            _ => {}
        }
    }
    Some(String::from_utf8_lossy(&content).into_owned())
}

fn contains_dev_null(source: &SourceFile, root: Node<'_>) -> bool {
    let mut found = false;
    for_each_descendant(root, |node| {
        if found {
            return;
        }
        if let Some(content) = plain_content(source, node) {
            if !content.is_empty() && content.to_ascii_lowercase() == "/dev/null" {
                found = true;
            }
        }
    });
    found
}

fn collect_strings<'a>(root: Node<'a>) -> Vec<Node<'a>> {
    fn walk<'a>(node: Node<'a>, out: &mut Vec<Node<'a>>) {
        if node.kind() == "string" {
            out.push(node);
        }
        let mut cur = node.walk();
        for child in node.children(&mut cur) {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

fn acceptable(node: Node<'_>) -> bool {
    node.parent().is_some_and(|p| matches!(p.kind(), "array" | "pair"))
}

fn null_regexp() -> regex::Regex {
    regex::RegexBuilder::new(r"^(/dev/null|NUL:?)$")
        .case_insensitive(true)
        .build()
        .expect("static regex")
}

impl Cop for FileNull {
    fn name(&self) -> &'static str {
        "Style/FileNull"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn uses_source_phase(&self) -> bool {
        true
    }

    fn check_source(
        &self,
        source: &SourceFile,
        tree: &tree_sitter::Tree,
        _code_map: &crate::parse::codemap::CodeMap,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let has_dev_null = contains_dev_null(source, tree.root_node());
        let nodes = collect_strings(tree.root_node());
        let regexp = null_regexp();
        for node in nodes {
            let Some(value) = plain_content(source, node) else {
                continue;
            };
            if value.is_empty() || acceptable(node) {
                continue;
            }
            if value.to_ascii_lowercase() == "nul" && !has_dev_null {
                continue;
            }
            if !regexp.is_match(&value) {
                continue;
            }
            report_null_string(self, source, node, &value, &mut corrections, diagnostics);
        }
    }
}

/// Diagnostic + `File::NULL` replacement for a hardcoded null-device string.
fn report_null_string(
    cop: &FileNull,
    source: &SourceFile,
    node: Node<'_>,
    value: &str,
    corrections: &mut Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop
        .diagnostic(source, line, col, format!("Use `File::NULL` instead of `{value}`."));
    diag.highlight_length = node.end_byte() - node.start_byte();
    if push_replace(corrections, node.start_byte(), node.end_byte(), "File::NULL", cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FileNull, "cops/style/file_null");
}
