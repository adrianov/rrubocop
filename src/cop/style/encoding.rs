//! Style/Encoding — unnecessary utf-8 encoding magic comments.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/encoding.rb

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct Encoding;

const MSG: &str = "Unnecessary utf-8 encoding comment.";

/// Parsed magic-comment line info.
struct Magic {
    valid: bool,
    encoding: Option<String>,
}

const MAGIC_TOKENS: &[&str] = &[
    "encoding",
    "coding",
    "frozen_string_literal",
    "shareable_constant_value",
];

fn magic_comment(line: &str) -> Magic {
    let mut encoding = None;
    let mut valid = false;
    for &token in MAGIC_TOKENS {
        let Some(after) = token_value_suffix(line, token) else {
            continue;
        };
        valid = true;
        if !matches!(token, "encoding" | "coding") {
            continue;
        }
        if let Some(value) = encoding_value(after) {
            encoding = Some(value);
        }
    }
    Magic { valid, encoding }
}

/// Text after `token` when the line declares `token: value` / `token = value`.
fn token_value_suffix<'a>(line: &'a str, token: &str) -> Option<&'a str> {
    let pos = line.find(token)?;
    let after = line[pos + token.len()..].trim_start();
    (after.starts_with(':') || after.starts_with('=')).then_some(after)
}

/// Encoded value declared by an `encoding:` / `coding:` suffix.
fn encoding_value(after: &str) -> Option<String> {
    let value: String = after[1..]
        .trim_start_matches([' ', '"', '\''])
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '.')
        .collect();
    (!value.is_empty()).then_some(value)
}

fn is_utf8(enc: &str) -> bool {
    enc.eq_ignore_ascii_case("utf-8") || enc.eq_ignore_ascii_case("utf8")
}

impl Cop for Encoding {
    fn name(&self) -> &'static str {
        "Style/Encoding"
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
        _tree: &tree_sitter::Tree,
        _code_map: &crate::parse::codemap::CodeMap,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let text = String::from_utf8_lossy(source.as_bytes());
        if text.is_empty() {
            return;
        }
        for (idx, raw_line) in text.lines().enumerate() {
            if raw_line.starts_with("#!") {
                continue;
            }
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            let magic = magic_comment(line);
            if !magic.valid {
                // Stop scanning at the first non-magic line (parity with MagicComment).
                return;
            }
            if let Some(enc) = &magic.encoding {
                if is_utf8(enc) {
                    register_offense(
                        self,
                        source,
                        idx + 1,
                        line,
                        &mut corrections,
                        diagnostics,
                    );
                }
            }
        }
    }
}

fn register_offense(
    cop: &Encoding,
    source: &SourceFile,
    line_number: usize,
    line: &str,
    corrections: &mut Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let start = source.line_start(line_number).unwrap_or(0);
    let (line_num, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line_num, col, MSG.to_string());
    diag.highlight_length = line.chars().count().max(1);
    if let Some(corr) = corrections.as_deref_mut() {
        // Remove the whole line plus surrounding blank if it only holds the comment.
        push_line_removal(corr, source, start, cop);
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// Remove the whole magic-comment line up to (and including) its newline.
fn push_line_removal(
    corr: &mut Vec<Correction>,
    source: &SourceFile,
    start: usize,
    cop: &Encoding,
) {
    let bytes = source.as_bytes();
    let mut end = start;
    while end < bytes.len() && bytes[end] != b'\n' {
        end += 1;
    }
    corr.push(Correction {
        start,
        end: (end + 1).min(bytes.len()),
        replacement: String::new(),
        cop_name: cop.name(),
        cop_index: 0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Encoding, "cops/style/encoding");
}
