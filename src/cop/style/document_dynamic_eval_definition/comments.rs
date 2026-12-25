//! Comment-block and heredoc-text analysis for Style/DocumentDynamicEvalDefinition.

use tree_sitter::Node;

use crate::cop::shared::{collect_comments, node_bytes, node_line};
use crate::parse::source::SourceFile;

use super::{comment_blocks, has_inline_comment, source_lines, strip_inline_comments};

pub(super) fn heredoc_body(begin: Node<'_>) -> Option<Node<'_>> {
    let mut cur = begin;
    loop {
        let parent = cur.parent()?;
        let mut c = parent.walk();
        let found = parent.children(&mut c).find(|s| s.kind() == "heredoc_body");
        if let Some(body) = found {
            return Some(body);
        }
        cur = parent;
    }
}

pub(super) fn interpolations(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .filter(|c| c.is_named() && c.kind() == "interpolation")
        .collect()
}

fn line_span(node: Node<'_>) -> std::ops::RangeInclusive<usize> {
    (node.start_position().row + 1)..=(node.end_position().row + 1)
}

/// Regexp source built from the evaluated string: interpolations -> `.+`.
fn comment_regexp(source: &SourceFile, arg: Node<'_>) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut cur = arg.walk();
    for child in arg.children(&mut cur) {
        if let Some(part) = regexp_part(source, child) {
            parts.push(part);
        }
    }
    Some(parts.join(""))
}

/// Regexp fragment contributed by one child of the evaluated string.
fn regexp_part(source: &SourceFile, child: Node<'_>) -> Option<String> {
    match child.kind() {
        "interpolation" => Some(".+".to_string()),
        "string_content" | "heredoc_content" => escaped_content(source, child),
        _ => None,
    }
}

/// Escaped literal fragment; whitespace-only content collapses to `\s+`,
/// comment-stripped-only content contributes nothing.
fn escaped_content(source: &SourceFile, child: Node<'_>) -> Option<String> {
    let src = String::from_utf8_lossy(node_bytes(source, child)).into_owned();
    if src.trim().is_empty() {
        return Some("\\s+".to_string());
    }
    let trimmed = strip_inline_comments(&src).trim().to_string();
    if trimmed.is_empty() {
        return None;
    }
    Some(format!("\\s*{}", regex::escape(&trimmed)))
}

/// Every interpolation of the string sits on a line with an inline comment.
pub(super) fn inline_comment_docs(source: &SourceFile, arg: Node<'_>) -> bool {
    let lines = source_lines(source);
    let interps = interpolations(arg);
    !interps.is_empty()
        && interps.iter().all(|interp| {
            let l = node_line(source, *interp);
            lines
                .get(l - 1)
                .is_some_and(|line| has_inline_comment(line))
        })
}

/// A comment block (heredoc body or preceding comments) matches the
/// interpolated-appearance regexp.
pub(super) fn comment_block_docs(source: &SourceFile, root: Node<'_>, body: Node<'_>) -> bool {
    let lines = source_lines(source);
    let mut blocks = comment_blocks(&spanned_lines(&lines, line_span(body)));
    blocks.extend(comment_blocks(&preceding_comments(
        source, root, body, &lines,
    )));
    matches_block(source, body, &blocks)
}

/// Some comment block (or their join) matches the body's regexp.
fn matches_block(source: &SourceFile, body: Node<'_>, blocks: &[String]) -> bool {
    if blocks.is_empty() {
        return false;
    }
    let Some(pattern) = comment_regexp(source, body) else {
        return false;
    };
    let Ok(re) = regex::Regex::new(&pattern) else {
        return false;
    };
    blocks.iter().any(|b| re.is_match(b)) || re.is_match(&blocks.join("\n"))
}

/// (line-number, text) pairs for every line in `span`.
fn spanned_lines(lines: &[String], span: std::ops::RangeInclusive<usize>) -> Vec<(usize, String)> {
    span.filter_map(|l| lines.get(l - 1).cloned().map(|line| (l, line)))
        .collect()
}

/// Comments that live inside the parent span of `body`, as text pairs.
fn preceding_comments(
    source: &SourceFile,
    root: Node<'_>,
    body: Node<'_>,
    lines: &[String],
) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    let Some(parent) = body.parent() else {
        return out;
    };
    let span = line_span(parent);
    for comment in collect_comments(root) {
        let l = node_line(source, comment);
        if span.contains(&l) {
            out.push((l, lines.get(l - 1).cloned().unwrap_or_default()));
        }
    }
    out
}
