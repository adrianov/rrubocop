//! RSpec/SortMetadata — sort trailing symbol and hash-pair metadata.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{METADATA_CALLS, RSPEC_INCLUDE};
use crate::cop::rspec::metadata_args::{
    self, braced_hash, pair_key_bytes, sym_sort_key, trailing_symbols,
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

fn join_nodes(source: &SourceFile, nodes: &[Node<'_>]) -> String {
    nodes
        .iter()
        .map(|n| String::from_utf8_lossy(node_bytes(source, *n)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn pairs_replacement(source: &SourceFile, pairs: &[Node<'_>], hash: Option<Node<'_>>) -> String {
    let body = join_nodes(
        source,
        &sorted_by_key(pairs, |n| pair_key_bytes(source, n).unwrap_or(b"")),
    );
    if hash.is_some_and(|h| braced_hash(source, h)) {
        format!("{{{body}}}")
    } else {
        body
    }
}

fn sorted_source(
    source: &SourceFile,
    symbols: &[Node<'_>],
    pairs: &[Node<'_>],
    hash: Option<Node<'_>>,
) -> String {
    let mut parts = Vec::new();
    let syms = sorted_by_key(symbols, |n| sym_sort_key(source, n));
    if !syms.is_empty() {
        parts.push(join_nodes(source, &syms));
    }
    if !pairs.is_empty() {
        parts.push(pairs_replacement(source, pairs, hash));
    }
    parts.join(", ")
}

fn pair_hash<'a>(pairs: &[Node<'a>], hash: Option<Node<'a>>) -> Option<Node<'a>> {
    (!pairs.is_empty()).then_some(hash).flatten()
}

fn crime_start(symbols: &[Node<'_>], pairs: &[Node<'_>], hash: Option<Node<'_>>) -> Option<usize> {
    symbols
        .first()
        .map(|n| n.start_byte())
        .or_else(|| pair_hash(pairs, hash).map(|h| h.start_byte()))
        .or_else(|| pairs.first().map(|n| n.start_byte()))
}

fn crime_end(symbols: &[Node<'_>], pairs: &[Node<'_>], hash: Option<Node<'_>>) -> Option<usize> {
    pair_hash(pairs, hash)
        .map(|h| h.end_byte())
        .or_else(|| pairs.last().map(|n| n.end_byte()))
        .or_else(|| symbols.last().map(|n| n.end_byte()))
}

/// Span covering trailing symbols through a non-empty hash/`}` when present.
fn crime_range(
    symbols: &[Node<'_>],
    pairs: &[Node<'_>],
    hash: Option<Node<'_>>,
) -> Option<(usize, usize)> {
    Some((
        crime_start(symbols, pairs, hash)?,
        crime_end(symbols, pairs, hash)?,
    ))
}

fn report(
    cop: &SortMetadata,
    source: &SourceFile,
    symbols: &[Node<'_>],
    pairs: &[Node<'_>],
    hash: Option<Node<'_>>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some((start, end)) = crime_range(symbols, pairs, hash) else {
        return;
    };
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    if push_replace(
        corrections,
        start,
        end,
        sorted_source(source, symbols, pairs, hash),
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
    report(
        cop,
        source,
        &symbols,
        &meta.pairs,
        meta.hash,
        diagnostics,
        corrections,
    );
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
    use crate::cop::shared::for_each_descendant;
    use crate::parse::{parse_ruby, source::SourceFile};

    crate::cop_fixture_tests!(SortMetadata, "cops/rspec/sort_metadata");

    fn collect_corrections(src: &str) -> Vec<Correction> {
        let source = SourceFile::from_bytes("x_spec.rb", src.as_bytes().to_vec());
        let tree = parse_ruby(&source).unwrap();
        let mut diags = Vec::new();
        let mut corrs = Vec::new();
        for_each_descendant(tree.root_node(), |node| {
            if matches!(node.kind(), "call" | "command") {
                check_call(
                    &SortMetadata,
                    &source,
                    node,
                    &mut diags,
                    &mut Some(&mut corrs),
                );
            }
        });
        corrs
    }

    fn apply(src: &str, mut corrs: Vec<Correction>) -> String {
        corrs.sort_by(|a, b| b.start.cmp(&a.start));
        let mut out = src.as_bytes().to_vec();
        for c in corrs {
            out.splice(c.start..c.end, c.replacement.into_bytes());
        }
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn braced_hash_with_symbols_keeps_braces() {
        let src = "describe 'x', :b, {c: true, a: true} do\nend\n";
        assert_eq!(
            apply(src, collect_corrections(src)),
            "describe 'x', :b, {a: true, c: true} do\nend\n"
        );
    }

    #[test]
    fn braced_hash_alone_keeps_braces() {
        let src = "describe 'x', {c: true, a: true} do\nend\n";
        assert_eq!(
            apply(src, collect_corrections(src)),
            "describe 'x', {a: true, c: true} do\nend\n"
        );
    }

    #[test]
    fn empty_braced_hash_is_preserved() {
        let src = "describe 'x', :b, :a, {} do\nend\n";
        assert_eq!(
            apply(src, collect_corrections(src)),
            "describe 'x', :a, :b, {} do\nend\n"
        );
    }
}
