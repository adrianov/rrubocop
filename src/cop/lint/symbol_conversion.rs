//! Lint/SymbolConversion — `'str'.to_sym`, `:'unnecessarily_quoted'`,
//! and quoted hash keys that don't need quotes.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/symbol_conversion.rb
//! Options: EnforcedStyle strict (default) | consistent.

use tree_sitter::Node;

use crate::cop::shared::node_text;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

mod inspect;
mod keys;

use inspect::{content_text, properly_quoted, requires_quotes, symbol_inspect, symbol_value};
use keys::{
    correct_hash_key, correct_inconsistent_keys, has_interpolation, report_symbol, symbol_keys,
};

/// Lint/SymbolConversion.
pub struct SymbolConversion;

const MSG: &str = "Unnecessary symbol conversion; use `%s` instead.";
const MSG_CONSISTENCY: &str = "Symbol hash key should be quoted for consistency; use `%s` instead.";

// ---------------------------------------------------------------------------
// Cop
// ---------------------------------------------------------------------------

fn hash_pass(
    cop: &SymbolConversion,
    source: &SourceFile,
    style: &str,
    hash: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let keys = symbol_keys(source, hash);
    if style != "consistent" {
        for key in &keys {
            correct_hash_key(
                cop,
                source,
                style,
                key,
                diagnostics,
                corrections.as_deref_mut(),
            );
        }
        return;
    }
    if keys.iter().any(|k| requires_quotes(&k.value)) {
        correct_inconsistent_keys(cop, source, &keys, diagnostics, corrections);
    } else {
        for key in &keys {
            correct_hash_key(
                cop,
                source,
                style,
                key,
                diagnostics,
                corrections.as_deref_mut(),
            );
        }
    }
}

fn to_sym_pass(
    cop: &SymbolConversion,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let Some(recv) = node.child_by_field_name("receiver") else {
        return;
    };
    let Some(correction) = to_sym_correction(source, recv) else {
        return;
    };
    let message = MSG.replace("%s", &correction);
    report_symbol(
        cop,
        source,
        node,
        correction,
        message,
        diagnostics,
        corrections,
    );
}

fn to_sym_correction(source: &SourceFile, recv: Node<'_>) -> Option<String> {
    match recv.kind() {
        // `:"#{x}".to_sym`: the receiver is an interpolated *symbol* (dsym),
        // not a plain string/symbol — the reference never converts it.
        "delimited_symbol" if has_interpolation(recv) => None,
        "simple_symbol" | "delimited_symbol" => Some(symbol_inspect(
            &symbol_value(source, recv).unwrap_or_default(),
        )),
        "string" if !has_interpolation(recv) => Some(symbol_inspect(
            &content_text(source, recv).unwrap_or_default(),
        )),
        "string" => {
            // interpolated string: keep the interpolation inside `:"..."`.
            let src = node_text(source, recv);
            Some(format!(":\"{}\"", &src[1..src.len() - 1]))
        }
        _ => None,
    }
}

fn plain_symbol_pass(
    cop: &SymbolConversion,
    source: &SourceFile,
    style: &str,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    match node.parent().map(|p| p.kind()) {
        Some("alias") | Some("symbol_array") => return,
        Some("pair") if style == "consistent" => return, // handled by the hash pass
        _ => {}
    }
    // Interpolated symbols (`:"#{x}?"`, dsym) are not plain-symbol literals;
    // the reference `on_sym` never sees them.
    if has_interpolation(node) {
        return;
    }
    let Some(value) = symbol_value(source, node) else {
        return;
    };
    let node_source = node_text(source, node);
    let correction = symbol_inspect(&value);
    if properly_quoted(style, &node_source, &correction) {
        return;
    }
    let message = MSG.replace("%s", &correction);
    report_symbol(
        cop,
        source,
        node,
        correction,
        message,
        diagnostics,
        corrections,
    );
}

impl Cop for SymbolConversion {
    fn name(&self) -> &'static str {
        "Lint/SymbolConversion"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false // Enabled: pending
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "hash", "simple_symbol", "delimited_symbol"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to_sym", b"intern"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let style = config.get_str("EnforcedStyle", "strict");
        match node.kind() {
            "call" => to_sym_pass(self, source, node, diagnostics, corrections),
            "hash" => hash_pass(self, source, style, node, diagnostics, corrections),
            _ => plain_symbol_pass(self, source, style, node, diagnostics, corrections),
        }
    }
}

#[cfg(test)]
mod tests {
    /// Interpolated symbols are dsym nodes, never flagged.
    #[test]
    fn interpolated_symbols_not_flagged() {
        crate::testutil::assert_cop_no_offenses_full(
            &SymbolConversion,
            b"send(:\"#{x}?\")\npublic_send(:\"a#{b}\", 1)\nh = { :\"#{k}\" => 1 }\n",
        );
    }

    /// Single-quoted symbols and labels are properly quoted (reference
    /// allows the single→double quote conversion).
    #[test]
    fn single_quoted_symbols_not_flagged() {
        crate::testutil::assert_cop_no_offenses_full(
            &SymbolConversion,
            b"let(:'X-Api-Token') { v }\nh = { 'User-Agent': 1, 'My Campaign': 2 }\n",
        );
    }
    use super::*;
    crate::cop_fixture_tests!(SymbolConversion, "cops/lint/symbol_conversion");

    /// `EnforcedStyle: consistent` quotes every key when one needs quoting.
    #[test]
    fn consistent_style_fixtures() {
        let mut cfg = CopConfig::default();
        cfg.options.insert(
            "EnforcedStyle".into(),
            serde_yml::Value::String("consistent".into()),
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &SymbolConversion,
            concat!(
                "x = { a: 1, 'b-c': 2 }\n",
                "      ^ Lint/SymbolConversion: Symbol hash key should be quoted for consistency; use `\"a\":` instead.\n",
            )
            .as_bytes(),
            cfg.clone(),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &SymbolConversion,
            b"x = { 'a': 1, 'b-c': 2 }\n",
            cfg,
        );
    }
}
