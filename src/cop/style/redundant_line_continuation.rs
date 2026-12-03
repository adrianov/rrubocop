//! Style/RedundantLineContinuation — drop needless trailing `\`.
//! Covers common RuboCop cases; skips reparse of exotic edge cases.

use tree_sitter::Tree;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::codemap::CodeMap;
use crate::parse::source::SourceFile;

pub struct RedundantLineContinuation;

const MSG: &str = "Redundant line continuation.";

impl Cop for RedundantLineContinuation {
    fn name(&self) -> &'static str {
        "Style/RedundantLineContinuation"
    }

    fn uses_source_phase(&self) -> bool {
        true
    }

    fn check_source(
        &self,
        source: &SourceFile,
        _tree: &Tree,
        code_map: &CodeMap,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let bytes = source.as_bytes();
        let mut i = 0;
        while i + 1 < bytes.len() {
            if bytes[i] == b'\\' && bytes[i + 1] == b'\n' && !code_map.covers(i) {
                if redundant_at(bytes, i) {
                    let (line, col) = source.offset_to_line_col(i);
                    diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
                }
                i += 2;
                continue;
            }
            i += 1;
        }
    }
}

fn redundant_at(bytes: &[u8], slash: usize) -> bool {
    let before = last_code(bytes, slash);
    let after = first_code(bytes, slash + 2);
    !significant(before, after) && looks_noise(before, after)
}

fn significant(before: Option<u8>, after: Option<u8>) -> bool {
    matches!(after, Some(b'+') | Some(b'-'))
        || (after == Some(b'(') && before.is_some_and(is_ident_end))
        || string_concat(before, after)
}

fn looks_noise(before: Option<u8>, after: Option<u8>) -> bool {
    after == Some(b'.')
        || matches!(
            before,
            Some(b'.') | Some(b',') | Some(b':') | Some(b'[') | Some(b'{') | Some(b'(')
        )
}

fn last_code(bytes: &[u8], at: usize) -> Option<u8> {
    let mut i = at;
    while i > 0 {
        i -= 1;
        if !bytes[i].is_ascii_whitespace() {
            return Some(bytes[i]);
        }
    }
    None
}

fn first_code(bytes: &[u8], mut i: usize) -> Option<u8> {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    bytes.get(i).copied()
}

fn is_ident_end(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'?' || b == b'!'
}

fn string_concat(before: Option<u8>, after: Option<u8>) -> bool {
    matches!(before, Some(b'\'') | Some(b'"') | Some(b'/'))
        && matches!(after, Some(b'\'') | Some(b'"') | Some(b'/'))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RedundantLineContinuation,
        "cops/style/redundant_line_continuation"
    );
}
