//! Hash-key pass for Lint/SymbolConversion: `a:`, `:'a' =>`, `:"a" =>`,
//! `'a':` string labels, plus the `consistent`-style quoting report.

use tree_sitter::Node;

use super::{
    MSG, MSG_CONSISTENCY, SymbolConversion, content_text, properly_quoted, requires_quotes,
    symbol_inspect,
};
use crate::cop::Cop;
use crate::cop::shared::node_text;
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub(super) struct KeyNode<'a> {
    pub(super) node: Node<'a>,
    pub(super) value: String,
    pub(super) colon_form: bool,
}

/// One diagnostic plus its correction for a replaced key.
pub(super) fn report_symbol(
    cop: &SymbolConversion,
    source: &SourceFile,
    span: Node<'_>,
    replacement: String,
    message: String,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(span.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message);
    if let Some(corr) = corrections.as_deref_mut() {
        corr.push(Correction {
            start: span.start_byte(),
            end: span.end_byte(),
            replacement,
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// Symbol hash keys: `a:`, `:'a' =>`, `:"a" =>` and string labels `'a':`.
pub(super) fn symbol_keys<'a>(source: &SourceFile, hash: Node<'a>) -> Vec<KeyNode<'a>> {
    let mut out = Vec::new();
    let mut cur = hash.walk();
    for pair in hash.named_children(&mut cur).filter(|c| c.kind() == "pair") {
        let Some(key) = pair.child_by_field_name("key") else {
            continue;
        };
        let colon_form = separator_is_colon(pair, key);
        if let Some(entry) = hash_entry(source, key, colon_form) {
            out.push(entry);
        }
    }
    out
}

fn hash_entry<'a>(source: &SourceFile, key: Node<'a>, colon_form: bool) -> Option<KeyNode<'a>> {
    match key.kind() {
        "hash_key_symbol" => Some(KeyNode {
            node: key,
            value: node_text(source, key),
            colon_form,
        }),
        // `:"#{k}" => v` is an interpolated symbol key — never converted.
        "delimited_symbol" if !has_interpolation(key) => Some(KeyNode {
            node: key,
            value: content_text(source, key).unwrap_or_default(),
            colon_form,
        }),
        "string" if colon_form && !has_interpolation(key) => Some(KeyNode {
            node: key,
            value: content_text(source, key).unwrap_or_default(),
            colon_form,
        }),
        _ => None,
    }
}

fn separator_is_colon(pair: Node<'_>, key: Node<'_>) -> bool {
    pair.children(&mut pair.walk())
        .skip_while(|c| c.id() != key.id())
        .find(|c| !c.is_named() && (c.kind() == ":" || c.kind() == "=>"))
        .is_some_and(|c| c.kind() == ":")
}

pub(super) fn has_interpolation(node: Node<'_>) -> bool {
    let mut stack = vec![node];
    while let Some(n) = stack.pop() {
        if n.kind() == "interpolation" {
            return true;
        }
        let mut cur = n.walk();
        stack.extend(n.children(&mut cur));
    }
    false
}

pub(super) fn correct_hash_key(
    cop: &SymbolConversion,
    source: &SourceFile,
    style: &str,
    key: &KeyNode<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    // Operators etc. are not valid bare hash keys — ignored (reference).
    let Some(first) = key.value.chars().next() else {
        return;
    };
    if !(first.is_ascii_alphanumeric() || first == '_') {
        return;
    }
    let mut correction = symbol_inspect(&key.value);
    if key.colon_form {
        correction = correction
            .strip_prefix(':')
            .unwrap_or(&correction)
            .to_string();
    }
    let node_source = node_text(source, key.node);
    if properly_quoted(style, &node_source, &correction) {
        return;
    }
    let shown = if key.colon_form {
        format!("{correction}:")
    } else {
        correction.clone()
    };
    let message = MSG.replace("%s", &shown);
    report_symbol(
        cop,
        source,
        key.node,
        correction,
        message,
        diagnostics,
        corrections,
    );
}

pub(super) fn correct_inconsistent_keys(
    cop: &SymbolConversion,
    source: &SourceFile,
    keys: &[KeyNode<'_>],
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    for key in keys {
        if requires_quotes(&key.value) {
            continue;
        }
        let quoted = format!("\"{}\"", key.value);
        let node_source = node_text(source, key.node);
        if properly_quoted("consistent", &node_source, &quoted) {
            continue;
        }
        let message = MSG_CONSISTENCY.replace("%s", &format!("{quoted}:"));
        report_symbol(
            cop,
            source,
            key.node,
            quoted,
            message,
            diagnostics,
            corrections.as_deref_mut(),
        );
    }
}
