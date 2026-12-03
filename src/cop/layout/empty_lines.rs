//! Layout/EmptyLines — two or more consecutive blank lines (RuboCop-style).

use tree_sitter::{Node, Tree};

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::codemap::CodeMap;
use crate::parse::source::SourceFile;

pub struct EmptyLines;

fn is_blank(line: &[u8]) -> bool {
    line.iter().all(|&b| b == b' ' || b == b'\t' || b == b'\r')
}

fn is_comment_only(line: &[u8]) -> bool {
    line.iter()
        .position(|&b| b != b' ' && b != b'\t' && b != b'\r')
        .and_then(|i| line.get(i))
        == Some(&b'#')
}

fn report_at(
    cop: &dyn Cop,
    source: &SourceFile,
    line_1based: usize,
    line_start: usize,
    line_len: usize,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let mut diag = cop.diagnostic(
        source,
        line_1based,
        0,
        "Extra blank line detected.".into(),
    );
    if let Some(corr) = corrections {
        let end = (line_start + line_len + 1).min(source.as_bytes().len());
        if end > line_start {
            corr.push(Correction {
                start: line_start,
                end,
                replacement: String::new(),
                cop_name: cop.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
    }
    diagnostics.push(diag);
}

fn string_line_mask(source: &SourceFile, tree: &Tree) -> Vec<bool> {
    let mut mask = vec![false; source.lines().count()];
    mark_strings(tree.root_node(), source, &mut mask);
    mask
}

fn mark_strings(node: Node<'_>, source: &SourceFile, mask: &mut [bool]) {
    if matches!(
        node.kind(),
        "string" | "heredoc_body" | "chained_string" | "regex" | "percent_string"
    ) {
        let start = source.offset_to_line_col(node.start_byte()).0;
        let end = source
            .offset_to_line_col(node.end_byte().saturating_sub(1))
            .0;
        for line in start..=end {
            if let Some(slot) = mask.get_mut(line.saturating_sub(1)) {
                *slot = true;
            }
        }
    }
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        mark_strings(child, source, mask);
    }
}

enum LineKind {
    Blank,
    Comment,
    Code,
    String,
}

fn line_kind(line: &[u8], in_string: bool) -> LineKind {
    if in_string {
        LineKind::String
    } else if is_blank(line) {
        LineKind::Blank
    } else if is_comment_only(line) {
        LineKind::Comment
    } else {
        LineKind::Code
    }
}

fn flush_if_code(
    seen_code: bool,
    cop: &dyn Cop,
    source: &SourceFile,
    run: &mut Vec<(usize, usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if seen_code {
        flush_run(cop, source, run, diagnostics, corrections);
    }
    run.clear();
}

struct Scan<'a> {
    seen_code: bool,
    byte_offset: usize,
    blank_run: Vec<(usize, usize, usize)>,
    cop: &'a dyn Cop,
    source: &'a SourceFile,
}

impl<'a> Scan<'a> {
    fn feed(
        &mut self,
        i: usize,
        line: &[u8],
        in_string: bool,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: &mut Option<&mut Vec<Correction>>,
    ) {
        match line_kind(line, in_string) {
            LineKind::Blank => self.blank_run.push((i, self.byte_offset, line.len())),
            LineKind::Comment => flush_if_code(
                self.seen_code,
                self.cop,
                self.source,
                &mut self.blank_run,
                diagnostics,
                corrections,
            ),
            LineKind::Code => {
                flush_if_code(
                    self.seen_code,
                    self.cop,
                    self.source,
                    &mut self.blank_run,
                    diagnostics,
                    corrections,
                );
                self.seen_code = true;
            }
            LineKind::String => self.blank_run.clear(),
        }
        self.byte_offset += line.len() + 1;
    }

    fn finish(
        mut self,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: &mut Option<&mut Vec<Correction>>,
    ) {
        flush_if_code(
            self.seen_code,
            self.cop,
            self.source,
            &mut self.blank_run,
            diagnostics,
            corrections,
        );
    }
}

fn scan_blanks(
    cop: &dyn Cop,
    source: &SourceFile,
    skip: &[bool],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if !source.as_bytes().windows(3).any(|w| w == b"\n\n\n") {
        return;
    }
    let mut scan = Scan {
        seen_code: false,
        byte_offset: 0,
        blank_run: Vec::new(),
        cop,
        source,
    };
    for (i, line) in source.lines().enumerate() {
        scan.feed(
            i,
            line,
            skip.get(i).copied().unwrap_or(false),
            diagnostics,
            corrections,
        );
    }
    scan.finish(diagnostics, corrections);
}

fn flush_run(
    cop: &dyn Cop,
    source: &SourceFile,
    run: &[(usize, usize, usize)],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    for &(idx, start, len) in run.iter().skip(1) {
        report_at(cop, source, idx + 1, start, len, diagnostics, corrections);
    }
}

impl Cop for EmptyLines {
    fn name(&self) -> &'static str {
        "Layout/EmptyLines"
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
        tree: &Tree,
        _code_map: &CodeMap,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        scan_blanks(
            self,
            source,
            &string_line_mask(source, tree),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyLines, "cops/layout/empty_lines");

    #[test]
    fn no_offense_inside_string() {
        crate::testutil::assert_cop_no_offenses_full(
            &EmptyLines,
            b"result = \"test\n\n\nstring\"\n",
        );
    }

    #[test]
    fn no_offense_comment_only_file() {
        crate::testutil::assert_cop_no_offenses_full(&EmptyLines, b"#comment\n\n\n#more\n");
    }
}
