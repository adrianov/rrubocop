//! Magic-comment handling for Style/MutableConstant.

use tree_sitter::Node;

use crate::cop::shared::for_each_descendant;
use crate::parse::source::SourceFile;

pub(super) const SCV_VALID: [&str; 4] = [
    "none",
    "literal",
    "experimental_everything",
    "experimental_copy",
];
pub(super) const SCV_ENABLED: [&str; 3] = ["literal", "experimental_everything", "experimental_copy"];

pub(super) fn leading_comment_lines(source: &SourceFile) -> Vec<&str> {
    let mut out = Vec::new();
    for line in source.lines() {
        let Ok(s) = std::str::from_utf8(line) else {
            break;
        };
        let t = s.trim();
        if !(t.is_empty() || t.starts_with('#')) {
            break;
        }
        out.push(s);
    }
    out
}

/// Magic-comment directive value: `# key: value` (Emacs `-*-` forms aside).
fn magic_value(line: &str, key: &str) -> Option<String> {
    let t = line.trim();
    let rest = t.strip_prefix('#')?.trim();
    // keep only the comment body, dropping any trailing text comment
    let idx = rest.find(key)?;
    let after = rest[idx + key.len()..].strip_prefix(':')?.trim_start();
    let end = after.find(char::is_whitespace).unwrap_or(after.len());
    Some(after[..end].to_string())
}

pub(super) fn frozen_string_literals_enabled(source: &SourceFile) -> bool {
    for line in leading_comment_lines(source) {
        match magic_value(line, "frozen_string_literal").as_deref() {
            Some("true") => return true,
            Some("false") => return false,
            _ => {}
        }
    }
    false
}

/// Most recent valid `shareable_constant_value` comment in scope for `line`.
pub(super) fn recent_shareable_value(source: &SourceFile, last_line: usize) -> Option<String> {
    let lines: Vec<&[u8]> = source.lines().take(last_line).collect();
    for line in lines.iter().rev() {
        let Ok(s) = std::str::from_utf8(line) else {
            continue;
        };
        if let Some(v) = magic_value(s, "shareable_constant_value") {
            if SCV_VALID.contains(&v.as_str()) {
                return Some(v);
            }
        }
    }
    None
}

pub(super) fn has_interpolation(node: Node<'_>) -> bool {
    let mut found = false;
    for_each_descendant(node, |n| {
        if n.kind() == "interpolation" {
            found = true;
        }
    });
    found
}

fn find_heredoc_body<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.parent()?.children(&mut cur).find(|c| c.kind() == "heredoc_body")
}

/// RuboCop `FrozenStringLiteral#frozen_string_literal?`.
pub(super) fn frozen_string_literal(source: &SourceFile, node: Node<'_>, target: f64) -> bool {
    if !frozen_string_literals_enabled(source) {
        return false;
    }
    match node.kind() {
        "string" => target < 3.0 || !has_interpolation(node),
        "heredoc_beginning" => {
            target < 3.0 || find_heredoc_body(node).is_some_and(|b| !has_interpolation(b))
        }
        _ => false,
    }
}

pub(super) fn shareable_constant_value(source: &SourceFile, node: Node<'_>, target: f64) -> bool {
    if target < 3.0 {
        return false;
    }
    let last_line = source.offset_to_line_col(node.end_byte()).0;
    recent_shareable_value(source, last_line).is_some_and(|v| SCV_ENABLED.contains(&v.as_str()))
}
