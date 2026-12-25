use crate::cop::shared::collect_comments;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::codemap::CodeMap;
use crate::parse::source::SourceFile;

/// Lint/CopDirectiveSyntax — strictly formatted `# rubocop:` directives.
pub struct CopDirectiveSyntax;

const COMMON_MSG: &str = "Malformed directive comment detected.";
const MISSING_MODE_MSG: &str = "The mode name is missing.";
const INVALID_MODE_MSG: &str = "The mode name must be one of `enable`, `disable`, or `todo`.";
const MISSING_COP_MSG: &str = "The cop name is missing.";
const MALFORMED_COPS_MSG: &str = "Cop names must be separated by commas. \
Comment in the directive must start with `--`.";

const MODES: &[&str] = &["disable", "enable", "todo"];

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn skip_spaces(text: &[u8], i: usize) -> usize {
    i + text[i..].iter().take_while(|&&b| b == b' ' || b == b'\t').count()
}

/// `#\s*rubocop\s*:\s*` — returns the offset after the marker.
fn marker_end(text: &[u8]) -> Option<usize> {
    let lead = text.iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    if text.get(lead) != Some(&b'#') {
        return None;
    }
    colon_after_marker(text, skip_spaces(text, lead + 1))
}

fn colon_after_marker(text: &[u8], word: usize) -> Option<usize> {
    if !text[word..].starts_with(b"rubocop") {
        return None;
    }
    let colon = skip_spaces(text, word + b"rubocop".len());
    (text.get(colon) == Some(&b':')).then(|| skip_spaces(text, colon + 1))
}

/// Scans one cop name `([A-Za-z]\w+/)*[A-Za-z]\w+`; returns its end offset.
fn cop_name_end(text: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    let mut last_seg_end = None;
    loop {
        if !text.get(i).is_some_and(|&b| b.is_ascii_alphabetic()) {
            break;
        }
        i += 1;
        i += text[i..].iter().take_while(|&&b| is_word_byte(b)).count();
        last_seg_end = Some(i);
        if text.get(i) == Some(&b'/') {
            i += 1;
        } else {
            break;
        }
    }
    last_seg_end.filter(|&end| end > start)
}

/// End offset of the space-delimited mode token starting at `i`.
fn mode_end(text: &[u8], i: usize) -> usize {
    text[i..]
        .iter()
        .position(|&b| b == b' ')
        .map_or(text.len(), |p| i + p)
}

fn is_space_byte(b: u8) -> bool {
    b == b' ' || b == b'\t'
}

/// Offset just past a comma-separated cop list starting at `i`.
fn scan_cops(text: &[u8], mut i: usize) -> Option<usize> {
    i = skip_spaces(text, i);
    i = cop_name_end(text, i)?;
    loop {
        i = skip_spaces(text, i);
        if text.get(i) != Some(&b',') {
            return Some(i);
        }
        i = skip_spaces(text, i + 1);
        i = cop_name_end(text, i)?;
    }
}

fn mode_problem(text: &[u8], i: usize) -> Option<String> {
    let mode = &text[i..mode_end(text, i)];
    if mode.is_empty() {
        return Some(format!("{COMMON_MSG} {MISSING_MODE_MSG}"));
    }
    if !MODES.iter().any(|m| mode == m.as_bytes()) {
        return Some(format!("{COMMON_MSG} {INVALID_MODE_MSG}"));
    }
    if text[mode_end(text, i)..].iter().all(|&b| is_space_byte(b)) {
        return Some(format!("{COMMON_MSG} {MISSING_COP_MSG}"));
    }
    None
}

fn cops_problem(text: &[u8], i: usize) -> Option<String> {
    let malformed = || format!("{COMMON_MSG} {MALFORMED_COPS_MSG}");
    let Some(end) = scan_cops(text, i) else {
        return Some(malformed());
    };
    let rest = skip_spaces(text, end);
    if text[rest..].starts_with(b"--") || rest == text.len() {
        None
    } else {
        Some(malformed())
    }
}

/// None = fine (or not a directive); Some = the offense message.
fn directive_message(text: &[u8]) -> Option<String> {
    let Some(i) = marker_end(text) else {
        return None;
    };
    mode_problem(text, i).or_else(|| cops_problem(text, mode_end(text, i)))
}

impl Cop for CopDirectiveSyntax {
    fn name(&self) -> &'static str {
        "Lint/CopDirectiveSyntax"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn uses_source_phase(&self) -> bool {
        true
    }

    fn check_source(
        &self,
        source: &SourceFile,
        tree: &tree_sitter::Tree,
        _code_map: &CodeMap,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        for comment in collect_comments(tree.root_node()) {
            let bytes = &source.as_bytes()[comment.start_byte()..comment.end_byte()];
            let Some(message) = directive_message(bytes) else {
                continue;
            };
            let (line, col) = source.offset_to_line_col(comment.start_byte());
            diagnostics.push(self.diagnostic(source, line, col, message));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(CopDirectiveSyntax, "cops/lint/cop_directive_syntax");
}
