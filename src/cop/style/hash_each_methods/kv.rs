//! `keys.each`/`values.each` rewrites for Style/HashEachMethods, block-pass
//! and block forms.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, method_node, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::guards::{allowed_receiver, block_call, format_message, text as call_text};
use super::HashEachMethods;

/// `hash.keys.each { }` → `kv_each` hit: (each-call, keys|values).
pub(super) fn kv_each<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<(Node<'a>, &'a [u8])> {
    let call = block_call(block)?;
    if call_method_name(source, call) != Some(b"each") {
        return None;
    }
    let inner = call_receiver(call)?;
    let method = call_method_name(source, inner)?;
    if method != b"keys" && method != b"values" {
        return None;
    }
    Some((call, method))
}

/// `hash.keys.each(&:sym)` — block-pass form.
pub(super) fn check_block_pass(
    cop: &HashEachMethods,
    source: &SourceFile,
    call: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    if !has_block_pass(call) {
        return;
    }
    let Some((inner, method)) = keys_values_receiver(source, call) else {
        return;
    };
    let Some(root) = call_receiver(inner) else {
        return;
    };
    if allowed_receiver(source, root, config) {
        return;
    }
    report_block_pass(cop, source, call, inner, method, corrections, diagnostics);
}

/// Diagnostic + `keys.each` → `each_key` selector replacement.
fn report_block_pass(
    cop: &HashEachMethods,
    source: &SourceFile,
    call: Node<'_>,
    inner: Node<'_>,
    method: &[u8],
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some((selector, each_sel)) = method_node(inner).zip(method_node(call)) else {
        return;
    };
    let prefer = prefer_method(method);
    let sel_start = selector.start_byte();
    let message = kv_message(source, sel_start, each_sel.end_byte(), &prefer);
    let (line, col) = source.offset_to_line_col(sel_start);
    let mut diag = cop.diagnostic(source, line, col, message);
    if push_replace(&mut corrections, sel_start, each_sel.end_byte(), prefer.clone(), cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// Call arguments carry an explicit symbol block pass (`&:sym`); anonymous
/// `&` and `&var` never match (reference `(block_pass (sym _))`).
fn has_block_pass(call: Node<'_>) -> bool {
    call.child_by_field_name("arguments")
        .map(|args| {
            let mut cur = args.walk();
            args.children(&mut cur)
                .filter(|c| c.kind() == "block_argument")
                .any(|c| {
                    c.named_child(0)
                        .is_some_and(|s| matches!(s.kind(), "simple_symbol" | "symbol"))
                })
        })
        .unwrap_or(false)
}

/// (call, method) of the `keys`/`values` call under the each.
fn keys_values_receiver<'a>(source: &'a SourceFile, call: Node<'a>) -> Option<(Node<'a>, &'a [u8])> {
    let inner = call_receiver(call)?;
    let method = call_method_name(source, inner).unwrap_or(b"");
    (method == b"keys" || method == b"values").then_some((inner, method))
}

/// `hash.keys.each { }` — replace with `each_key`/`each_value`.
pub(super) fn register_kv(
    cop: &HashEachMethods,
    source: &SourceFile,
    target: Node<'_>,
    method: &[u8],
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let Some((inner, inner_sel, each_sel)) = kv_parts(source, target, config) else {
        return;
    };
    let prefer = prefer_method(method);
    let message = kv_message(source, inner_sel.start_byte(), each_sel.end_byte(), &prefer);
    let (line, col) = source.offset_to_line_col(inner_sel.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message);
    if let Some(corr) = corrections.as_deref_mut() {
        kv_replacement(source, target, inner, &prefer, corr, cop.name());
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// (keys call, keys selector, each selector) unless an allowed receiver intervenes.
fn kv_parts<'a>(
    source: &'a SourceFile,
    target: Node<'a>,
    config: &CopConfig,
) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    let inner = call_receiver(target)?;
    let root = call_receiver(inner)?;
    if allowed_receiver(source, root, config) {
        return None;
    }
    Some((inner, method_node(inner)?, method_node(target)?))
}

/// `hash.keys.each` → `hash.each_key`; implicit receiver keeps bare form.
fn kv_replacement(
    source: &SourceFile,
    target: Node<'_>,
    inner: Node<'_>,
    prefer: &str,
    corr: &mut Vec<Correction>,
    cop_name: &'static str,
) {
    let replacement = match call_receiver(inner) {
        Some(recv) => format!("{}.{}", call_text(source, recv), prefer),
        None => prefer.to_string(),
    };
    corr.push(Correction {
        start: target.start_byte(),
        end: target.end_byte(),
        replacement,
        cop_name,
        cop_index: 0,
    });
}

/// `keys` → `each_key`, `values` → `each_value`.
fn prefer_method(method: &[u8]) -> String {
    format!("each_{}", String::from_utf8_lossy(&method[..method.len() - 1]))
}

/// `Use \`each_key\` instead of \`keys.each\`.` over the selector..each span.
fn kv_message(source: &SourceFile, start: usize, end: usize, prefer: &str) -> String {
    let current = String::from_utf8_lossy(&source.as_bytes()[start..end]).into_owned();
    format_message(prefer, &current)
}
