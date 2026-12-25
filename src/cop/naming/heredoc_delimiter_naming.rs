//! Naming/HeredocDelimiterNaming — meaningful heredoc delimiters.
//!
//! Reference: rubocop 1.77.0 Naming/HeredocDelimiterNaming + Heredoc mixin.

use regex::Regex;
use tree_sitter::Node;

use crate::cop::naming::heredoc_delimiter_case::{find_heredoc_end, heredoc_delimiter_span, root_of};
use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct HeredocDelimiterNaming;

/// RuboCop default.yml ForbiddenDelimiters (`/(^|\s)(EO[A-Z]{1}|END)(\s|$)/i`).
const DEFAULT_FORBIDDEN: &[&str] = &[r"/(^|\s)(EO[A-Z]{1}|END)(\s|$)/i"];

fn forbidden_regexes(config: &CopConfig) -> Vec<Regex> {
    let entries: Vec<String> = match config.options.get("ForbiddenDelimiters") {
        Some(serde_yml::Value::Sequence(items)) => items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        _ => DEFAULT_FORBIDDEN.iter().map(|s| s.to_string()).collect(),
    };
    entries.iter().filter_map(|e| build_regex(e)).collect()
}

/// Accept `/pattern/flags` regex literals and bare pattern strings.
fn build_regex(entry: &str) -> Option<Regex> {
    let (body, flags) = match entry.strip_prefix('/') {
        Some(rest) => match rest.rfind('/') {
            Some(idx) => (&rest[..idx], &rest[idx + 1..]),
            None => (rest, ""),
        },
        None => (entry, ""),
    };
    let mut src = String::new();
    if flags.contains('i') {
        src.push_str("(?i)");
    }
    src.push_str(body);
    Regex::new(&src).ok()
}

fn meaningful(delim: &str, regexes: &[Regex]) -> bool {
    // Heredoc mixin: `return false unless /\w/.match?(delimiters)` (ASCII \w).
    if !delim.bytes().any(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return false;
    }
    !regexes.iter().any(|re| re.is_match(delim))
}

/// RuboCop: `node.children.empty?` — heredoc body without content.
fn heredoc_body_is_empty(source: &SourceFile, end: Option<Node<'_>>) -> bool {
    let Some(end) = end else {
        return true;
    };
    let Some(body) = end.parent() else {
        return true;
    };
    if body.kind() != "heredoc_body" {
        return true;
    }
    let mut cur = body.walk();
    body.named_children(&mut cur).all(|c| {
        c.kind() == "heredoc_end"
            || (c.kind() == "heredoc_content"
                && node_bytes(source, c).iter().all(|b| b.is_ascii_whitespace()))
    })
}

impl Cop for HeredocDelimiterNaming {
    fn name(&self) -> &'static str {
        "Naming/HeredocDelimiterNaming"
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
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let open = node_bytes(source, node);
        let Some((ds, de)) = heredoc_delimiter_span(open) else {
            return;
        };
        let delim = String::from_utf8_lossy(&open[ds..de]).into_owned();
        let regexes = forbidden_regexes(config);
        if meaningful(&delim, &regexes) {
            return;
        }
        let root = root_of(node);
        let end = find_heredoc_end(source, root, node.end_byte(), delim.as_bytes());
        let (line, column) = offense_position(source, node, end);
        diagnostics.push(
            self.diagnostic(source, line, column, "Use meaningful heredoc delimiters.".into()),
        );
    }
}

/// Empty heredoc: offense covers the whole heredoc (the opener line);
/// otherwise it covers the closing delimiter.
fn offense_position(
    source: &SourceFile,
    node: Node<'_>,
    end: Option<Node<'_>>,
) -> (usize, usize) {
    if heredoc_body_is_empty(source, end) {
        source.offset_to_line_col(node.start_byte())
    } else {
        source.offset_to_line_col(end.unwrap().start_byte())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HeredocDelimiterNaming, "cops/naming/heredoc_delimiter_naming");

    #[test]
    fn eostring_is_meaningful() {
        crate::testutil::assert_cop_no_offenses_full(
            &HeredocDelimiterNaming,
            b"X = <<~EOSTRING\n  a\n  EOSTRING",
        );
    }

    #[test]
    fn case_insensitive_default_forbidden() {
        crate::testutil::assert_cop_offenses_full(
            &HeredocDelimiterNaming,
            b"X = <<~end\n  a\n  end\n  ^^^ Naming/HeredocDelimiterNaming: Use meaningful heredoc delimiters.\n",
        );
    }

    #[test]
    fn custom_forbidden_delimiters() {
        let mut config = CopConfig::default();
        config.options.insert(
            "ForbiddenDelimiters".into(),
            serde_yml::Value::Sequence(vec!["^DATA$".into()]),
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &HeredocDelimiterNaming,
            b"X = <<~DATA\n  a\n  DATA\n  ^^^ Naming/HeredocDelimiterNaming: Use meaningful heredoc delimiters.\n",
            config,
        );
    }
}
