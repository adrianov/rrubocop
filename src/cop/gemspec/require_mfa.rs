//! Gemspec/RequireMFA — `metadata['rubygems_mfa_required']` must be `'true'`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, for_each_descendant, named_kids, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

const MSG: &str = "`metadata['rubygems_mfa_required']` must be set to `'true'`.";

pub struct RequireMfa;

impl Cop for RequireMfa {
    fn name(&self) -> &'static str {
        "Gemspec/RequireMFA"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/*.gemspec"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["do_block", "block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !is_gem_specification_block(source, node) {
            return;
        }
        let metadata = metadata_value(source, node);
        let mfa = mfa_value(source, metadata);
        match mfa {
            Some(value) if is_true_string(source, value) => {}
            Some(value) => {
                report_existing_value(self, source, value, &mut corrections, diagnostics)
            }
            None => report_missing_mfa(self, source, node, &mut corrections, diagnostics),
        }
    }
}

fn report_existing_value(
    cop: &RequireMfa,
    source: &SourceFile,
    value: Node<'_>,
    corrections: &mut Option<&mut Vec<crate::correction::Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let start = value.start_byte();
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = node_bytes(source, value).len();
    diag.correctable = true;
    diag.corrected = push_replace(corrections, start, value.end_byte(), "'true'", cop.name());
    diagnostics.push(diag);
}

fn report_missing_mfa(
    cop: &RequireMfa,
    source: &SourceFile,
    node: Node<'_>,
    corrections: &mut Option<&mut Vec<crate::correction::Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // RuboCop's block node spans the full `Gem::Specification.new do … end`.
    let span_start = node.parent().map(|p| p.start_byte()).unwrap_or(node.start_byte());
    let (line, col) = source.offset_to_line_col(span_start);
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = highlight_len(source, span_start, node.end_byte());
    diag.correctable = true;
    diag.corrected = insert_mfa_line(
        corrections,
        source,
        node,
        block_param_name(source, node),
        cop.name(),
    );
    diagnostics.push(diag);
}

/// `Gem::Specification.new do |spec| ... end`
fn is_gem_specification_block(source: &SourceFile, block: Node<'_>) -> bool {
    let Some(call) = block.parent() else {
        return false;
    };
    if !matches!(call.kind(), "call" | "command" | "command_call") {
        return false;
    }
    if call_method_name(source, call) != Some(b"new") {
        return false;
    }
    let Some(recv) = call_receiver(call) else {
        return false;
    };
    recv.kind() == "scope_resolution"
        && recv
            .child_by_field_name("name")
            .map(|n| node_bytes(source, n) == b"Specification")
            .unwrap_or(false)
}

/// Argument of `metadata = <v>`, or the assigned value of
/// `metadata['rubygems_mfa_required'] = <v>`.
fn metadata_value<'a>(source: &SourceFile, block: Node<'a>) -> Option<Node<'a>> {
    fn walk<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
        if node.kind() == "assignment" {
            if let Some(left) = node.child_by_field_name("left") {
                if metadata_assignment(source, left) {
                    return node.child_by_field_name("right");
                }
            }
        }
        let mut cur = node.walk();
        node.children(&mut cur).find_map(|child| walk(source, child))
    }
    walk(source, block)
}

fn metadata_assignment(source: &SourceFile, left: Node<'_>) -> bool {
    match left.kind() {
        // `spec.metadata = v`: tree-sitter names the LHS call `metadata` (no `=`).
        "call" => {
            call_method_name(source, left) == Some(b"metadata") && call_receiver(left).is_some()
        }
        "element_reference" => metadata_index_assignment(source, left),
        _ => false,
    }
}

fn metadata_index_assignment(source: &SourceFile, left: Node<'_>) -> bool {
    let idx_key = element_index_key(source, left);
    let obj_is_metadata = left.child_by_field_name("object").is_some_and(|o| {
        o.kind() == "call"
            && call_method_name(source, o) == Some(b"metadata")
            && call_receiver(o).is_some()
    });
    obj_is_metadata && idx_key.as_deref() == Some("rubygems_mfa_required")
}

fn element_index_key(source: &SourceFile, access: Node<'_>) -> Option<String> {
    named_kids(access)
        .into_iter()
        .find(|c| c.kind() == "string")
        .and_then(|s| plain_string(source, s))
}

/// MFA value: the string itself, or the `pair` value inside a metadata hash.
fn mfa_value<'a>(source: &SourceFile, metadata: Option<Node<'a>>) -> Option<Node<'a>> {
    let metadata = metadata?;
    if metadata.kind() == "string" {
        return Some(metadata);
    }
    named_kids(metadata)
        .into_iter()
        .filter(|c| c.kind() == "pair")
        .find_map(|pair| mfa_pair_value(source, pair))
}

fn mfa_pair_value<'a>(source: &SourceFile, pair: Node<'a>) -> Option<Node<'a>> {
    let (key, value) = match named_kids(pair).as_slice() {
        [k, v] => (*k, *v),
        _ => return None,
    };
    (key.kind() == "string"
        && plain_string(source, key).as_deref() == Some("rubygems_mfa_required"))
    .then_some(value)
}

fn is_true_string(source: &SourceFile, value: Node<'_>) -> bool {
    value.kind() == "string" && plain_string(source, value).as_deref() == Some("true")
}

fn plain_string(source: &SourceFile, string_node: Node<'_>) -> Option<String> {
    let content = string_node
        .children(&mut string_node.walk())
        .find(|c| c.kind() == "string_content")?;
    Some(String::from_utf8_lossy(node_bytes(source, content)).into_owned())
}

/// Block parameter name (`spec`), defaulting to `spec`.
fn block_param_name(source: &SourceFile, block: Node<'_>) -> String {
    block
        .child_by_field_name("parameters")
        .and_then(|params| params.children(&mut params.walk()).find(|c| c.is_named()))
        .map(|p| String::from_utf8_lossy(node_bytes(source, p)).into_owned())
        .unwrap_or_else(|| "spec".to_string())
}

/// Autocorrect for the missing case: insert the directive after the last
/// metadata assignment, or right before the block's `end`.
fn insert_mfa_line(
    corrections: &mut Option<&mut Vec<crate::correction::Correction>>,
    source: &SourceFile,
    block: Node<'_>,
    var: String,
    cop_name: &'static str,
) -> bool {
    let line = format!("{var}.metadata['rubygems_mfa_required'] = 'true'");
    let last_meta = last_metadata_assignment(source, block);
    let (at, text) = match last_meta {
        Some(end) => (end, format!("\n{line}")),
        None => (block.end_byte() - closing_keyword_len(block), format!("{line}\n")),
    };
    push_replace(corrections, at, at, text, cop_name)
}

/// Byte offset just past the last `metadata` assignment inside the block.
fn last_metadata_assignment(source: &SourceFile, block: Node<'_>) -> Option<usize> {
    let mut last = None;
    for_each_descendant(block, |node| {
        if is_metadata_assignment_end(source, node) {
            last = Some(node.end_byte());
        }
    });
    last
}

fn is_metadata_assignment_end(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "assignment" {
        return false;
    }
    let Some(left) = node.child_by_field_name("left") else {
        return false;
    };
    match left.kind() {
        "call" => call_method_name(source, left) == Some(b"metadata="),
        "element_access" => left.child_by_field_name("object").is_some_and(|o| {
            o.kind() == "call" && call_method_name(source, o) == Some(b"metadata")
        }),
        _ => false,
    }
}

fn closing_keyword_len(block: Node<'_>) -> usize {
    if block.kind() == "do_block" {
        3 // `end`
    } else {
        1 // `}`
    }
}

fn highlight_len(source: &SourceFile, start: usize, end: usize) -> usize {
    let bytes = &source.as_bytes()[start..end];
    String::from_utf8_lossy(bytes.split(|&b| b == b'\n').next().unwrap_or(bytes))
        .chars()
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RequireMfa, "cops/gemspec/require_mfa");
}
