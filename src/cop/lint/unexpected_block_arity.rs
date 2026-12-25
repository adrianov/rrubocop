//! Lint/UnexpectedBlockArity — block takes fewer positional args than the
//! receiver method expects (per configured `Methods` table).
//!
//! Reference: rubocop 1.77.0 lib/rubocop/cop/lint/unexpected_block_arity.rb

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct UnexpectedBlockArity;

/// rubocop default.yml `Methods` (all expecting at least 2 args).
const DEFAULT_METHODS: [(&str, usize); 10] = [
    ("chunk_while", 2),
    ("each_with_index", 2),
    ("each_with_object", 2),
    ("inject", 2),
    ("max", 2),
    ("min", 2),
    ("minmax", 2),
    ("reduce", 2),
    ("slice_when", 2),
    ("sort", 2),
];

fn configured_arity(config: &CopConfig, name: &[u8]) -> Option<usize> {
    let table = config.options.get("Methods").and_then(|v| v.as_mapping())?;
    table.iter().find_map(|(k, v)| {
        let key = k.as_str()?;
        (key.as_bytes() == name)
            .then(|| v.as_u64().map(|n| n as usize))
            .flatten()
    })
}

fn expected_arity(config: &CopConfig, name: &[u8]) -> Option<usize> {
    configured_arity(config, name).or_else(|| {
        DEFAULT_METHODS
            .iter()
            .find(|(m, _)| m.as_bytes() == name)
            .map(|(_, arity)| *arity)
    })
}

/// Positional count per the reference: `arg`, `optarg`, `mlhs` count;
/// `restarg` means infinite; keyword args and block/forward args don't count.
/// Shadow args (`|a; b|`) are the `locals` field and are excluded.
fn arg_count(params: Node<'_>) -> usize {
    let mut count = 0;
    let mut cur = params.walk();
    for (idx, child) in params.children(&mut cur).enumerate() {
        if !child.is_named() || params.field_name_for_child(idx as u32) == Some("locals") {
            continue;
        }
        match child.kind() {
            "identifier" | "optional_parameter" | "destructured_parameter" => count += 1,
            "splat_parameter" => return usize::MAX,
            _ => {}
        }
    }
    count
}

/// Maximum `_N` referenced in the block body (numblock arity).
fn numbered_param_count(source: &SourceFile, node: Node<'_>) -> Option<usize> {
    let mut max = 0;
    scan_numbered(source, node, &mut max);
    (max > 0).then_some(max)
}

fn numbered_arity(source: &SourceFile, node: Node<'_>) -> Option<usize> {
    if node.kind() != "identifier" {
        return None;
    }
    let name = node_bytes(source, node);
    if name.len() < 2 || name[0] != b'_' || !name[1..].iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(&name[1..])
        .ok()
        .and_then(|digits| digits.parse::<usize>().ok())
}

fn has_own_parameters(node: Node<'_>) -> bool {
    matches!(node.kind(), "block" | "do_block")
        && node.child_by_field_name("parameters").is_some()
}

fn scan_numbered(source: &SourceFile, node: Node<'_>, max: &mut usize) {
    if has_own_parameters(node) {
        return;
    }
    if let Some(n) = numbered_arity(source, node) {
        *max = (*max).max(n);
        return;
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        scan_numbered(source, child, max);
    }
}

/// Bare `it` reference in a body without explicit parameters (Ruby 3.4 `it`).
fn body_uses_it(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() == "identifier" {
        return node_bytes(source, node) == b"it";
    }
    if matches!(node.kind(), "block" | "do_block") && node.child_by_field_name("parameters").is_some() {
        return false;
    }
    let mut cur = node.walk();
    node.children(&mut cur).any(|child| body_uses_it(source, child))
}

fn body_of(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("body")
}

impl Cop for UnexpectedBlockArity {
    fn name(&self) -> &'static str {
        "Lint/UnexpectedBlockArity"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["do_block", "block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(call) = node.parent() else {
            return;
        };
        // Blocks without any receiver (`reduce { }`) are always accepted.
        if call_receiver(call).is_none() {
            return;
        }
        let Some(method) = call_method_name(source, call) else {
            return;
        };
        let Some(expected) = expected_arity(config, method) else {
            return;
        };
        let ruby_version = config.get_f64("TargetRubyVersion", 2.7);
        let actual = match node.child_by_field_name("parameters") {
            Some(params) => arg_count(params),
            // numblock (`_1`) on 2.7+ or itblock (`it`) on 3.4+.
            None => anonymous_arity(source, body_of(node), ruby_version),
        };
        if actual >= expected {
            return;
        }
        report_arity_offense(self, source, call, method, expected, actual, diagnostics);
    }
}

fn report_arity_offense(
    cop: &UnexpectedBlockArity,
    source: &SourceFile,
    call: Node<'_>,
    method: &[u8],
    expected: usize,
    actual: usize,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let method_name = String::from_utf8_lossy(method);
    let message =
        format!("`{method_name}` expects at least {expected} positional arguments, got {actual}.");
    let (line, col) = source.offset_to_line_col(call.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message);
    diag.highlight_length = call.end_byte() - call.start_byte();
    diagnostics.push(diag);
}

/// Arity of a parameterless block: `_N` body refs (numblock, 2.7+), `it`
/// body ref (itblock, 3.4+), else zero (plain empty-args block).
fn anonymous_arity(source: &SourceFile, body: Option<Node<'_>>, version: f64) -> usize {
    if let Some(body) = body {
        if version >= 2.7 {
            if let Some(n) = numbered_param_count(source, body) {
                return n;
            }
        }
        if version >= 3.4 && body_uses_it(source, body) {
            return 1;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UnexpectedBlockArity, "cops/lint/unexpected_block_arity");
}
