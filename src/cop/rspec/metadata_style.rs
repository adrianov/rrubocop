//! RSpec/MetadataStyle — prefer symbol or `key: true` hash metadata.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{METADATA_CALLS, RSPEC_INCLUDE};
use crate::cop::rspec::metadata_args::{self, is_sym, pair_is_true, pair_key_bytes};
use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MetadataStyle;

fn style_msg(style: &str) -> String {
    format!("Use {style} style for metadata.")
}

/// Bare kwargs replace the pair; a sole braced `{ key: true }` replaces the hash.
/// Multi-pair braced hashes are reported without autocorrect (comma surgery).
fn symbol_span(pair: Node<'_>) -> Option<(usize, usize)> {
    if let Some(hash) = pair
        .parent()
        .filter(|p| matches!(p.kind(), "hash" | "bare_hash"))
    {
        let mut cur = hash.walk();
        let sole = hash
            .named_children(&mut cur)
            .filter(|n| n.kind() == "pair")
            .count()
            == 1;
        return sole.then_some((hash.start_byte(), hash.end_byte()));
    }
    Some((pair.start_byte(), pair.end_byte()))
}

fn report_pair_as_symbol(
    cop: &MetadataStyle,
    source: &SourceFile,
    pair: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(key) = pair_key_bytes(source, pair) else {
        return;
    };
    let (line, col) = source.offset_to_line_col(pair.start_byte());
    let mut diag = cop.diagnostic(source, line, col, style_msg("symbol"));
    if let Some((start, end)) = symbol_span(pair) {
        if push_replace(
            corrections,
            start,
            end,
            format!(":{}", String::from_utf8_lossy(key)),
            cop.name(),
        ) {
            diag.corrected = true;
        }
    }
    diagnostics.push(diag);
}

fn report_symbol_as_pair(
    cop: &MetadataStyle,
    source: &SourceFile,
    sym: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let name = node_bytes(source, sym);
    let name = name.strip_prefix(b":").unwrap_or(name);
    let (line, col) = source.offset_to_line_col(sym.start_byte());
    let mut diag = cop.diagnostic(source, line, col, style_msg("hash"));
    let replacement = format!("{}: true", String::from_utf8_lossy(name));
    if push_replace(
        corrections,
        sym.start_byte(),
        sym.end_byte(),
        replacement,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn check_call(
    cop: &MetadataStyle,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(meta) = metadata_args::from_call(source, node) else {
        return;
    };
    if config.get_str("EnforcedStyle", "symbol") == "symbol" {
        for pair in meta.pairs {
            if pair_is_true(pair) {
                report_pair_as_symbol(cop, source, pair, diagnostics, corrections);
            }
        }
        return;
    }
    for sym in meta.symbols {
        if is_sym(sym) {
            report_symbol_as_pair(cop, source, sym, diagnostics, corrections);
        }
    }
}

impl Cop for MetadataStyle {
    fn name(&self) -> &'static str {
        "RSpec/MetadataStyle"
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
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_call(self, source, node, config, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MetadataStyle, "cops/rspec/metadata_style");
}
