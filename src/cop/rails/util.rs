//! Shared helpers for Rails cops: offense reporting.

use tree_sitter::Node;

use crate::cop::Cop;
use crate::cop::shared::push_replace;
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

/// An offense over `start..end` with the edits that fix it (empty = not correctable).
pub struct Hit {
    pub start: usize,
    pub end: usize,
    pub msg: String,
    pub edits: Vec<(usize, usize, String)>,
}

impl Hit {
    pub fn new(start: usize, end: usize, msg: String) -> Self {
        Self {
            start,
            end,
            msg,
            edits: Vec::new(),
        }
    }

    pub fn node(node: Node<'_>, msg: String) -> Self {
        Self::new(node.start_byte(), node.end_byte(), msg)
    }

    pub fn edit(mut self, start: usize, end: usize, text: impl Into<String>) -> Self {
        self.edits.push((start, end, text.into()));
        self
    }
}

/// Record `hit` as a diagnostic and apply its edits for autocorrect.
pub fn emit(
    cop: &dyn Cop,
    source: &SourceFile,
    hit: Hit,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(hit.start);
    let mut diag = cop.diagnostic(source, line, col, hit.msg);
    diag.correctable = !hit.edits.is_empty();
    diag.highlight_length = highlight_len(source, hit.start, hit.end);
    for (start, end, text) in hit.edits {
        diag.corrected = push_replace(corrections, start, end, text, cop.name());
    }
    diagnostics.push(diag);
}

/// `emit` for an optional hit.
pub fn emit_opt(
    cop: &dyn Cop,
    source: &SourceFile,
    hit: Option<Hit>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if let Some(hit) = hit {
        emit(cop, source, hit, diagnostics, corrections);
    }
}

fn highlight_len(source: &SourceFile, start: usize, end: usize) -> usize {
    let bytes = &source.as_bytes()[start..end];
    String::from_utf8_lossy(bytes.split(|&b| b == b'\n').next().unwrap_or(bytes))
        .chars()
        .count()
}
