//! Inversion tables, messages and shared emit for Style/InverseMethods.

use tree_sitter::Node;

use crate::cop::shared::{node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub(super) const MSG: &str = "Use `{inverse}` instead of inverting `{method}`.";

pub(super) const CLASS_COMPARISON_METHODS: &[&[u8]] = &[b"<=", b">=", b"<", b">"];
pub(super) const SAFE_NAV_INCOMPATIBLE: &[&[u8]] =
    &[b"<=", b">=", b"<", b">", b"any?", b"none?"];

const DEFAULT_INVERSE_METHODS: &[(&str, &str)] = &[
    ("any?", "none?"),
    ("even?", "odd?"),
    ("==", "!="),
    ("=~", "!~"),
    ("<", ">="),
    (">", "<="),
];
pub(super) const DEFAULT_INVERSE_BLOCKS: &[(&str, &str)] =
    &[("select", "reject"), ("select!", "reject!")];

/// `InverseMethods` lookup: user config overlaid on defaults, both directions.
pub(super) fn lookup_inverse<'a>(config: &'a CopConfig, method: &[u8]) -> Option<&'a str> {
    lookup(config, "InverseMethods", DEFAULT_INVERSE_METHODS, method)
}

/// `InverseBlocks` lookup, same shape.
pub(super) fn lookup_block<'a>(config: &'a CopConfig, method: &[u8]) -> Option<&'a str> {
    lookup(config, "InverseBlocks", DEFAULT_INVERSE_BLOCKS, method)
}

fn lookup<'a>(
    config: &'a CopConfig,
    key: &str,
    defaults: &[(&'a str, &'a str)],
    method: &[u8],
) -> Option<&'a str> {
    for (k, v) in table(config, key, defaults) {
        if k.as_bytes() == method {
            return Some(v);
        }
    }
    None
}

/// User-provided pairs (both directions) with any untouched defaults kept.
fn table<'a>(
    config: &'a CopConfig,
    key: &str,
    defaults: &[(&'a str, &'a str)],
) -> Vec<(&'a str, &'a str)> {
    let mut out: Vec<(&str, &str)> = Vec::new();
    if let Some(serde_yml::Value::Mapping(m)) = config.options.get(key) {
        user_pairs(m, &mut out);
    }
    keep_defaults(defaults, &mut out);
    out
}

/// Both directions of every user pair.
fn user_pairs<'a>(m: &'a serde_yml::Mapping, out: &mut Vec<(&'a str, &'a str)>) {
    for (k, v) in m {
        let (Some(k), Some(v)) = (k.as_str(), v.as_str()) else {
            continue;
        };
        let k = k.trim_start_matches(':');
        let v = v.trim_start_matches(':');
        out.push((k, v));
        out.push((v, k));
    }
}

/// Untouched defaults appended (both directions).
fn keep_defaults<'a>(defaults: &[(&'a str, &'a str)], out: &mut Vec<(&'a str, &'a str)>) {
    for &(k, v) in defaults {
        let names = [k, v];
        if !out.iter().any(|(a, _)| names.contains(a)) {
            out.push((k, v));
            out.push((v, k));
        }
    }
}

/// Camel-case constant body (`Integer`, `Data::Sentinel`), the class-hierarchy tell.
pub(super) fn camel_case_constant(source: &SourceFile, node: Node<'_>) -> bool {
    if !matches!(node.kind(), "constant" | "scoped_constant") {
        return false;
    }
    let text = node_text(source, node);
    let text = text.trim_start_matches("::");
    let upper = text.bytes().filter(u8::is_ascii_uppercase).count();
    let lower = text.bytes().filter(u8::is_ascii_lowercase).count();
    upper >= 1 && lower >= 1
}

pub(super) fn msg(inverse: &str, method: &str) -> String {
    MSG.replace("{inverse}", inverse).replace("{method}", method)
}

pub(super) fn emit(
    cop: &dyn Cop,
    source: &SourceFile,
    start: usize,
    end: usize,
    msg: String,
    edits: &[(usize, usize, String)],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.correctable = !edits.is_empty();
    diag.highlight_length = highlight_len(source, start, end);
    for (s, e, t) in edits {
        push_replace(corrections, *s, *e, t.clone(), cop.name());
    }
    diag.corrected = !edits.is_empty();
    diagnostics.push(diag);
}

fn highlight_len(source: &SourceFile, start: usize, end: usize) -> usize {
    let bytes = &source.as_bytes()[start..end];
    String::from_utf8_lossy(bytes.split(|&b| b == b'\n').next().unwrap_or(bytes))
        .chars()
        .count()
}
