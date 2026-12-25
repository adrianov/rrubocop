//! Naming/HeredocDelimiterCase — enforce configured heredoc delimiter case.
//!
//! Reference: rubocop 1.77.0 Naming/HeredocDelimiterCase + Heredoc mixin.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct HeredocDelimiterCase;

/// Byte range of the delimiter inside a heredoc opener (`<<-SQL`, `<<~'EOS'`).
/// Mirrors the Heredoc mixin `OPENING_DELIMITER` capture.
pub(crate) fn heredoc_delimiter_span(opener: &[u8]) -> Option<(usize, usize)> {
    if opener.len() < 3 || &opener[..2] != b"<<" {
        return None;
    }
    let mut i = 2;
    if matches!(opener.get(i), Some(b'-') | Some(b'~')) {
        i += 1;
    }
    let quote = match opener.get(i) {
        Some(&q @ (b'\'' | b'"' | b'`')) => {
            i += 1;
            Some(q)
        }
        _ => None,
    };
    let start = i;
    let end = delimiter_end(opener, start, quote);
    if end == start {
        None
    } else {
        Some((start, end))
    }
}

/// Byte just past the delimiter: at the closing quote, whitespace, or EOS.
fn delimiter_end(opener: &[u8], mut i: usize, quote: Option<u8>) -> usize {
    while i < opener.len() {
        let b = opener[i];
        if Some(b) == quote || b.is_ascii_whitespace() {
            break;
        }
        i += 1;
    }
    i
}

pub(crate) fn root_of(node: Node<'_>) -> Node<'_> {
    let mut x = node;
    while let Some(p) = x.parent() {
        x = p;
    }
    x
}

/// First `heredoc_end` node after `after` whose text is exactly `delim`.
pub(crate) fn find_heredoc_end<'a>(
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

impl Cop for HeredocDelimiterCase {
    fn name(&self) -> &'static str {
        "Naming/HeredocDelimiterCase"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["heredoc_beginning"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let open = node_bytes(source, node);
        let Some((ds, de)) = heredoc_delimiter_span(open) else {
            return;
        };
        let delim = String::from_utf8_lossy(&open[ds..de]).into_owned();
        let style = config.get_str("EnforcedStyle", "uppercase");
        let correct = corrected_delimiter(style, &delim);
        // Delimiters without letters (or already-cased ones) are correct.
        if correct == delim {
            return;
        }
        push_case_offense(
            self,
            source,
            node,
            ds,
            de,
            end_of(source, node, &delim),
            style,
            &correct,
            &mut corrections,
            diagnostics,
        );
    }
}

fn corrected_delimiter(style: &str, delim: &str) -> String {
    if style == "lowercase" {
        delim.to_lowercase()
    } else {
        delim.to_uppercase()
    }
}

fn end_of<'a>(source: &'a SourceFile, node: Node<'a>, delim: &str) -> Node<'a> {
    let root = root_of(node);
    find_heredoc_end(source, root, node.end_byte(), delim.as_bytes())
        .unwrap_or(node)
}

#[allow(clippy::too_many_arguments)]
fn push_case_offense(
    cop: &HeredocDelimiterCase,
    source: &SourceFile,
    node: Node<'_>,
    ds: usize,
    de: usize,
    end: Node<'_>,
    style: &str,
    correct: &str,
    corrections: &mut Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let correct = correct.to_string();
    let name = cop.name();
    let node_start = node.start_byte();
    let (line, column) = source.offset_to_line_col(end.start_byte());
    let mut diag =
        cop.diagnostic(source, line, column, format!("Use {style} heredoc delimiters."));
    if push_replace(corrections, node_start + ds, node_start + de, correct.clone(), name)
        && end != node
    {
        push_replace(corrections, end.start_byte(), end.end_byte(), correct, name);
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HeredocDelimiterCase, "cops/naming/heredoc_delimiter_case");

    #[test]
    fn lowercase_style_flags_uppercase_delimiters() {
        let mut config = CopConfig::default();
        config
            .options
            .insert("EnforcedStyle".into(), serde_yml::Value::String("lowercase".into()));
        crate::testutil::assert_cop_offenses_full_with_config(
            &HeredocDelimiterCase,
            b"X = <<-SQL\n  a\n  SQL\n  ^^^ Naming/HeredocDelimiterCase: Use lowercase heredoc delimiters.\n",
            config.clone(),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &HeredocDelimiterCase,
            b"X = <<-sql\n  a\n  sql\n",
            config,
        );
    }

    #[test]
    fn delimiters_without_letters_are_skipped() {
        crate::testutil::assert_cop_no_offenses_full(&HeredocDelimiterCase, b"X = <<-123\n  a\n  123\n");
    }

    #[test]
    fn quoted_delimiters_checked() {
        crate::testutil::assert_cop_offenses_full(
            &HeredocDelimiterCase,
            b"X = <<-'Qt'\n  a\n  Qt\n  ^^ Naming/HeredocDelimiterCase: Use uppercase heredoc delimiters.\n",
        );
    }
}
