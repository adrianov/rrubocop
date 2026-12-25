//! Rails/SquishedSQLHeredocs — SQL heredocs should use `.squish`.
//!
//! Reference: rubocop-rails 2.32.0 Rails/SquishedSQLHeredocs.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SquishedSqlHeredocs;

const SQUISH: &str = ".squish";

/// Opening quote at `*i`, consuming it; the quote byte, or None.
fn opener_quote(opener: &[u8], i: &mut usize) -> Option<u8> {
    match opener.get(*i) {
        Some(&q @ (b'\'' | b'"' | b'`')) => {
            *i += 1;
            Some(q)
        }
        _ => None,
    }
}

/// Byte range of the delimiter inside a heredoc opener (`<<-SQL`, `<<~'EOS'`).
/// Mirrors the Heredoc mixin `OPENING_DELIMITER` capture.
fn delimiter_span(opener: &[u8]) -> Option<(usize, usize)> {
    if opener.len() < 3 || &opener[..2] != b"<<" {
        return None;
    }
    let mut i = 2;
    if matches!(opener.get(i), Some(b'-') | Some(b'~')) {
        i += 1;
    }
    let quote = opener_quote(opener, &mut i);
    let start = i;
    while i < opener.len() {
        let b = opener[i];
        if Some(b) == quote || b.is_ascii_whitespace() {
            break;
        }
        i += 1;
    }
    if i == start {
        None
    } else {
        Some((start, i))
    }
}

fn root_of(node: Node<'_>) -> Node<'_> {
    let mut x = node;
    while let Some(p) = x.parent() {
        x = p;
    }
    x
}

/// First `heredoc_end` node after `after` whose text is exactly `delim`.
fn find_heredoc_end<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    after: usize,
    delim: &[u8],
) -> Option<Node<'a>> {
    if node.kind() == "heredoc_end"
        && node.start_byte() > after
        && node_bytes(source, node) == delim
    {
        return Some(node);
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .find_map(|c| find_heredoc_end(source, c, after, delim))
}

/// Position after a quoted/bracketed marker opening at `i`; None when absent
/// or unclosed (the open byte is then copied verbatim).
fn marker_end(bytes: &[u8], i: usize) -> Option<usize> {
    let b = bytes[i];
    if b != b'"' && b != b'\'' && b != b'[' {
        return None;
    }
    let close = match b {
        b'[' => b']',
        other => other,
    };
    bytes[i + 1..]
        .iter()
        .position(|&c| c == close)
        .map(|pos| i + pos + 2)
}

/// Remove `(".+?")|('.+?')|(\[.+?\])` spans before scanning for `--`.
fn strip_identifier_markers(sql: &str) -> String {
    let bytes = sql.as_bytes();
    let mut out = String::with_capacity(sql.len());
    let mut i = 0;
    while i < bytes.len() {
        match marker_end(bytes, i) {
            Some(end) => i = end,
            None => {
                out.push(bytes[i] as char);
                i += 1;
            }
        }
    }
    out
}

/// `singleline_comments_present?`: any `--` outside markers means squishing
/// could change semantics, so the heredoc is skipped.
fn singleline_comments_present(source: &SourceFile, body: Node<'_>) -> bool {
    let mut cur = body.walk();
    let sql: String = body
        .named_children(&mut cur)
        .filter(|c| c.kind() != "heredoc_end")
        .map(|c| {
            String::from_utf8_lossy(node_bytes(source, c)).into_owned()
        })
        .collect();
    strip_identifier_markers(&sql).contains("--")
}

/// Already squished: `<<~SQL.squish` (parent is the chained `squish` call).
fn already_squished(source: &SourceFile, node: Node<'_>) -> bool {
    node.parent().is_some_and(|parent| {
        parent.kind() == "call"
            && parent
                .child_by_field_name("method")
                .is_some_and(|m| node_bytes(source, m) == b"squish")
    })
}

/// `singleline_comments_present?` inside the heredoc body, if resolvable.
fn body_has_comments(source: &SourceFile, node: Node<'_>) -> bool {
    find_heredoc_end(source, root_of(node), node.end_byte(), b"SQL")
        .and_then(|end| end.parent().filter(|p| p.kind() == "heredoc_body"))
        .is_some_and(|body| singleline_comments_present(source, body))
}

/// `.squish`-append hit on the heredoc opener.
fn squish_hit(node: Node<'_>, current: &str) -> Hit {
    let msg = format!("Use `{current}{SQUISH}` instead of `{current}`.");
    let mut hit = Hit::new(node.start_byte(), node.end_byte(), msg);
    hit.edits
        .push((node.end_byte(), node.end_byte(), SQUISH.to_string()));
    hit
}

fn check_heredoc(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let open = node_bytes(source, node);
    let Some((ds, de)) = delimiter_span(open) else {
        return;
    };
    if &open[ds..de] != b"SQL" {
        return;
    }
    if already_squished(source, node) || body_has_comments(source, node) {
        return;
    }
    let hit = squish_hit(node, &String::from_utf8_lossy(open));
    emit_opt(cop, source, Some(hit), diagnostics, corrections);
}

impl Cop for SquishedSqlHeredocs {
    fn name(&self) -> &'static str {
        "Rails/SquishedSQLHeredocs"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["heredoc_beginning"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_heredoc(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SquishedSqlHeredocs, "cops/rails/squished_sql_heredocs");
}
