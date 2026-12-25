//! Style/DocumentDynamicEvalDefinition — comment blocks documenting dynamic eval.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/document_dynamic_eval_definition.rb

mod comments;

use tree_sitter::Node;

use crate::cop::shared::call_method_name;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use comments::{comment_block_docs, heredoc_body, inline_comment_docs, interpolations};

pub struct DocumentDynamicEvalDefinition;

const MSG: &str = "Add a comment block showing its appearance if interpolated.";

const EVAL_METHODS: &[&[u8]] = &[b"eval", b"class_eval", b"module_eval", b"instance_eval"];

/// Does this eval string argument require documentation comments?
fn eval_string_needs_docs(source: &SourceFile, root: Node<'_>, arg: Node<'_>) -> bool {
    let is_heredoc = arg.kind() == "heredoc_beginning";
    let is_dstr = arg.kind() == "string" && !interpolations(arg).is_empty();
    if !is_heredoc && !is_dstr {
        return false;
    }
    if is_heredoc {
        let Some(body) = heredoc_body(arg) else {
            return false;
        };
        !(inline_comment_docs(source, body) || comment_block_docs(source, root, body))
    } else {
        !inline_comment_docs(source, arg)
    }
}

impl Cop for DocumentDynamicEvalDefinition {
    fn name(&self) -> &'static str {
        "Style/DocumentDynamicEvalDefinition"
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
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        for node in eval_calls(source, tree.root_node()) {
            let args = node.child_by_field_name("arguments");
            let Some(arg) = args.and_then(|a| a.children(&mut a.walk()).find(|c| c.is_named()))
            else {
                continue;
            };
            let root = tree.root_node();
            if !eval_string_needs_docs(source, root, arg) {
                continue;
            }
            push_diagnostic(self, source, diagnostics, node);
        }
    }
}

fn push_diagnostic(
    cop: &DocumentDynamicEvalDefinition,
    source: &SourceFile,
    diagnostics: &mut Vec<Diagnostic>,
    node: Node<'_>,
) {
    let sel = node.child_by_field_name("method").unwrap_or(node);
    let (line, col) = source.offset_to_line_col(sel.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = sel.end_byte() - sel.start_byte();
    diagnostics.push(diag);
}

fn eval_calls<'a>(source: &'a SourceFile, root: Node<'a>) -> Vec<Node<'a>> {
    fn walk<'a>(source: &SourceFile, node: Node<'a>, out: &mut Vec<Node<'a>>) {
        if matches!(node.kind(), "call" | "command" | "command_call")
            && call_method_name(source, node).is_some_and(|m| EVAL_METHODS.contains(&m))
        {
            out.push(node);
        }
        let mut cur = node.walk();
        for child in node.children(&mut cur) {
            walk(source, child, out);
        }
    }
    let mut out = Vec::new();
    walk(source, root, &mut out);
    out
}

/// Comment-looking line prefix (`^\s*#` not followed by `{`).
fn strip_block_comment(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    if !trimmed.starts_with('#') || trimmed[1..].starts_with('{') {
        return None;
    }
    Some(trimmed[1..].to_string())
}

/// Line contains a `#` that does not start an interpolation.
fn has_inline_comment(line: &str) -> bool {
    let bytes = line.as_bytes();
    bytes
        .iter()
        .enumerate()
        .any(|(i, &b)| b == b'#' && bytes.get(i + 1) != Some(&b'{'))
}

/// Adjacent comment lines merged into blocks (joined strings).
fn comment_blocks(lines: &[(usize, String)]) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    let mut prev_line: Option<usize> = None;
    for (idx, line) in lines {
        let Some(stripped) = strip_block_comment(line) else {
            continue;
        };
        if prev_line.is_some_and(|p| p + 1 == *idx) {
            if let Some(last) = blocks.last_mut() {
                last.push('\n');
                last.push_str(&stripped);
            }
        } else {
            blocks.push(stripped.clone());
        }
        prev_line = Some(*idx);
    }
    blocks
}

fn source_lines(source: &crate::parse::source::SourceFile) -> Vec<String> {
    String::from_utf8_lossy(source.as_bytes())
        .lines()
        .map(str::to_string)
        .collect()
}

/// Remove trailing comments from each line (`/\s*#(?!{).*/`).
fn strip_inline_comments(text: &str) -> String {
    text.lines()
        .map(|line| &line[..inline_comment_cut(line)])
        .collect::<Vec<_>>()
        .join("\n")
}

fn inline_comment_cut(line: &str) -> usize {
    let bytes = line.as_bytes();
    bytes
        .iter()
        .enumerate()
        .find(|(i, b)| **b == b'#' && bytes.get(i + 1) != Some(&b'{'))
        .map_or(line.len(), |(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        DocumentDynamicEvalDefinition,
        "cops/style/document_dynamic_eval_definition"
    );
}
