//! RSpec/DuplicatedMetadata — avoid duplicated metadata symbols.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::rspec::metadata_args;
use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct DuplicatedMetadata;
const MSG: &str = "Avoid duplicated metadata.";

fn strip_left_comma(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    while i > 0 && bytes[i - 1].is_ascii_whitespace() {
        i -= 1;
    }
    if i > 0 && bytes[i - 1] == b',' {
        i -= 1;
    }
    while i > 0 && bytes[i - 1].is_ascii_whitespace() {
        i -= 1;
    }
    i
}

fn report_dup(
    cop: &DuplicatedMetadata,
    source: &SourceFile,
    sym: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(sym.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.into());
    if push_replace(
        corrections,
        strip_left_comma(source.as_bytes(), sym.start_byte()),
        sym.end_byte(),
        "",
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn scan_symbols(
    cop: &DuplicatedMetadata,
    source: &SourceFile,
    symbols: &[Node<'_>],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let mut seen = Vec::new();
    for &sym in symbols {
        let key = node_bytes(source, sym).to_vec();
        if seen.iter().any(|s: &Vec<u8>| s == &key) {
            report_dup(cop, source, sym, diagnostics, corrections);
        } else {
            seen.push(key);
        }
    }
}

impl Cop for DuplicatedMetadata {
    fn name(&self) -> &'static str {
        "RSpec/DuplicatedMetadata"
    }
    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }
    fn supports_autocorrect(&self) -> bool {
        true
    }
    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(md) = metadata_args::from_call(source, node) else {
            return;
        };
        scan_symbols(self, source, &md.symbols, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DuplicatedMetadata, "cops/rspec/duplicated_metadata");
}
