//! Style/CommentedKeyword — no comments on the same line as
//! `class` / `module` / `def` / `begin` / `end` keywords.

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct CommentedKeyword;

const KEYWORDS: &[&str] = &["begin", "class", "def", "end", "module"];

impl Cop for CommentedKeyword {
    fn name(&self) -> &'static str {
        "Style/CommentedKeyword"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["comment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let (line_no, col) = source.offset_to_line_col(node.start_byte());
        let Some(line) = source.line_text(line_no) else {
            return;
        };
        let text = node_text_of(source, node);
        if !offensive(line, text) {
            return;
        }
        let keyword = keyword_of(line).unwrap_or("end");
        diagnostics.push(self.diagnostic(
            source,
            line_no,
            col,
            format!("Do not place comments on the same line as the `{keyword}` keyword."),
        ));
    }
}

fn node_text_of<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a str {
    std::str::from_utf8(&source.as_bytes()[node.start_byte()..node.end_byte()]).unwrap_or("")
}

fn keyword_of(line: &str) -> Option<&str> {
    // RuboCop REGEXP: /(?<keyword>\S+).*#/ — first whitespace-delimited token.
    let trimmed = line.trim_start();
    let hash = trimmed.find('#')?;
    if trimmed[..hash].is_empty() {
        return None;
    }
    trimmed.split_whitespace().next()
}

fn offensive(line: &str, comment_text: &str) -> bool {
    keyword_line_match(line).is_some()
        && !has_marker_guard(line)
        && !steep_guard(comment_text)
        && !rbs_inline_guard(line, comment_text)
}

/// `:nodoc:` / `:yields:` markers and directive comments are never offensive.
fn has_marker_guard(line: &str) -> bool {
    (line.contains(":nodoc:") && has_hash(line, ":nodoc:"))
        || has_hash(line, ":yields:")
        || is_directive_comment(line)
}

fn steep_guard(comment_text: &str) -> bool {
    comment_text.contains("steep:ignore") && steep_boundary(comment_text)
}

/// RBS::Inline annotations (`#[...]`, `#:`) on def/end lines.
fn rbs_inline_guard(line: &str, comment_text: &str) -> bool {
    let trimmed = comment_text.trim_start();
    (is_subclass_definition(line) && trimmed.starts_with("#["))
        || (is_method_or_end_definition(line) && trimmed.starts_with("#:"))
}

fn has_hash(line: &str, marker: &str) -> bool {
    match line.find('#') {
        Some(hash) => line[hash..].starts_with(marker) || {
            let after = &line[hash + 1..];
            let ws = after.len() - after.trim_start().len();
            after[ws..].starts_with(marker)
        },
        None => false,
    }
}

fn steep_boundary(text: &str) -> bool {
    match text.find("steep:ignore") {
        Some(idx) => text[idx + "steep:ignore".len()..]
            .chars()
            .next()
            .is_none_or(|c| c.is_whitespace()),
        None => false,
    }
}

fn is_directive_comment(line: &str) -> bool {
    // RuboCop DirectiveComment::DIRECTIVE_COMMENT_REGEXP (approximated).
    let Some(hash) = line.find('#') else {
        return false;
    };
    let rest = &line[hash + 1..];
    let trimmed = rest.trim_start();
    let Some(rest) = trimmed.strip_prefix("rubocop") else {
        return false;
    };
    let rest = rest.trim_start();
    let Some(rest) = rest.strip_prefix(':') else {
        return false;
    };
    let rest = rest.trim_start();
    for kw in ["disable", "enable", "todo"] {
        if let Some(rest) = rest.strip_prefix(kw) {
            return rest
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || c == ',');
        }
    }
    false
}

fn keyword_line_match(line: &str) -> Option<&'static str> {
    let trimmed = line.trim_start();
    for kw in KEYWORDS {
        if let Some(rest) = trimmed.strip_prefix(kw) {
            if rest.starts_with(char::is_whitespace) {
                return Some(kw);
            }
        }
    }
    None
}

fn is_subclass_definition(line: &str) -> bool {
    // /\A\s*class\s+(\w|::)+\s*<\s*(\w|::)+/
    let Some(rest) = line.trim_start().strip_prefix("class ") else {
        return false;
    };
    let rest = rest.trim_start();
    let Some((_name, rest)) = take_wordish(rest) else {
        return false;
    };
    let rest = rest.trim_start();
    let Some(rest) = rest.strip_prefix('<') else {
        return false;
    };
    let rest = rest.trim_start();
    take_wordish(rest).is_some()
}

fn take_wordish(s: &str) -> Option<(&str, &str)> {
    let end = s
        .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
        .unwrap_or(s.len());
    if end == 0 {
        return None;
    }
    Some((&s[..end], &s[end..]))
}

fn is_method_or_end_definition(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("def ") || trimmed.starts_with("end")
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(CommentedKeyword, "cops/style/commented_keyword");
}
