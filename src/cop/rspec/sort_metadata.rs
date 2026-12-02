//! RSpec/SortMetadata — sort trailing symbol and hash-pair metadata.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{METADATA_CALLS, RSPEC_INCLUDE};
use crate::cop::rspec::metadata_args::{
    self, pair_key_bytes, sym_sort_key, trailing_symbols,
};
use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SortMetadata;

const MSG: &str = "Sort metadata alphabetically.";

fn ascii_lower(b: u8) -> u8 {
    b.to_ascii_lowercase()
}

fn sorted_by_key<'a>(
    nodes: &[Node<'a>],
    key: impl Fn(Node<'a>) -> &'a [u8],
) -> Vec<Node<'a>> {
    let mut out = nodes.to_vec();
    out.sort_by(|a, b| {
        key(*a)
            .iter()
            .map(|&c| ascii_lower(c))
            .cmp(key(*b).iter().map(|&c| ascii_lower(c)))
    });
    out
}

fn same_order(a: &[Node<'_>], b: &[Node<'_>]) -> bool {
    a.iter().map(|n| n.id()).eq(b.iter().map(|n| n.id()))
}

fn already_sorted(source: &SourceFile, symbols: &[Node<'_>], pairs: &[Node<'_>]) -> bool {
    same_order(
        symbols,
        &sorted_by_key(symbols, |n| sym_sort_key(source, n)),
    ) && same_order(
        pairs,
        &sorted_by_key(pairs, |n| pair_key_bytes(source, n).unwrap_or(b"")),
    )
}

fn sorted_source(source: &SourceFile, symbols: &[Node<'_>], pairs: &[Node<'_>]) -> String {
    sorted_by_key(symbols, |n| sym_sort_key(source, n))
        .iter()
        .chain(sorted_by_key(pairs, |n| pair_key_bytes(source, n).unwrap_or(b"")).iter())
        .map(|n| String::from_utf8_lossy(node_bytes(source, *n)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn crime_range(symbols: &[Node<'_>], pairs: &[Node<'_>]) -> Option<(usize, usize)> {
    let first = symbols.first().or_else(|| pairs.first())?;
    let last = pairs.last().or_else(|| symbols.last())?;
    Some((first.start_byte(), last.end_byte()))
}

fn report(
    cop: &SortMetadata,
    source: &SourceFile,
    symbols: &[Node<'_>],
    pairs: &[Node<'_>],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some((start, end)) = crime_range(symbols, pairs) else {
        return;
    };
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    if push_replace(
        corrections,
        start,
        end,
        sorted_source(source, symbols, pairs),
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn check_call(
    cop: &SortMetadata,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(meta) = metadata_args::from_call(source, node) else {
        return;
    };
    let symbols = trailing_symbols(&meta.symbols);
    if symbols.is_empty() && meta.pairs.is_empty() {
        return;
    }
    if already_sorted(source, &symbols, &meta.pairs) {
        return;
    }
    report(cop, source, &symbols, &meta.pairs, diagnostics, corrections);
}

impl Cop for SortMetadata {
    fn name(&self) -> &'static str {
        "RSpec/SortMetadata"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        METADATA_CALLS
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_call(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SortMetadata, "cops/rspec/sort_metadata");
}
