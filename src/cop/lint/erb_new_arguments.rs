//! Lint/ErbNewArguments — `ERB.new` positional args instead of keywords.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/erb_new_arguments.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_receiver, is_const_named, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/ErbNewArguments.
pub struct ErbNewArguments;

const MESSAGE_SAFE_LEVEL: &str = "Passing safe_level with the 2nd argument of `ERB.new` is deprecated. Do not use it, and specify other arguments as keyword arguments.";
const MESSAGE_TRIM_MODE: &str = "Passing trim_mode with the 3rd argument of `ERB.new` is deprecated. Use keyword argument like `ERB.new(str, trim_mode: {})` instead.";
const MESSAGE_EOUTVAR: &str = "Passing eoutvar with the 4th argument of `ERB.new` is deprecated. Use keyword argument like `ERB.new(str, eoutvar: {})` instead.";

fn erb_new(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(recv) = call_receiver(node) else {
        return false;
    };
    if !is_const_named(source, recv, b"ERB") {
        return false;
    }
    node.child_by_field_name("method")
        .map(|m| node_bytes(source, m) == b"new")
        .unwrap_or(false)
}

fn message(index: usize, arg_source: &str) -> String {
    match index {
        0 => MESSAGE_SAFE_LEVEL.to_string(),
        1 => MESSAGE_TRIM_MODE.replace("{}", arg_source),
        _ => MESSAGE_EOUTVAR.replace("{}", arg_source),
    }
}

fn is_kwarg(node: Node<'_>) -> bool {
    node.kind() == "hash" || node.kind() == "pair"
}

/// `trim_mode:` / `eoutvar:` kwargs carried by the keyword arguments.
fn keyword_args(source: &SourceFile, args: &[Node<'_>]) -> [Option<String>; 2] {
    let mut out: [Option<String>; 2] = [None, None];
    for kw in args.iter().skip(1).copied() {
        for pair in pair_entries(kw) {
            apply_pair(source, pair, &mut out);
        }
    }
    out
}

/// Pair nodes carried by one keyword argument (hash payload or lone pair).
fn pair_entries(kw: Node<'_>) -> Vec<Node<'_>> {
    if kw.kind() == "hash" {
        let mut cur = kw.walk();
        kw.named_children(&mut cur)
            .filter(|c| c.kind() == "pair")
            .collect()
    } else if kw.kind() == "pair" {
        vec![kw]
    } else {
        Vec::new()
    }
}

fn apply_pair(source: &SourceFile, pair: Node<'_>, out: &mut [Option<String>; 2]) {
    let Some(key) = pair.child_by_field_name("key") else {
        return;
    };
    let value = pair
        .child_by_field_name("value")
        .map(|v| node_bytes(source, v).to_vec())
        .unwrap_or_default();
    let text = String::from_utf8_lossy(&value).into_owned();
    match node_bytes(source, key) {
        b"trim_mode" | b":trim_mode" => out[0] = Some(format!("trim_mode: {text}")),
        b"eoutvar" | b":eoutvar" => out[1] = Some(format!("eoutvar: {text}")),
        _ => {}
    }
}

/// Legacy positional args override kwargs, matching the reference cop.
fn overridden(
    source: &SourceFile,
    args: &[Node<'_>],
    mut kwargs: [Option<String>; 2],
) -> [Option<String>; 2] {
    kwargs[0] = positional_override(source, args.get(2).copied(), "trim_mode").or(kwargs[0].take());
    kwargs[1] = positional_override(source, args.get(3).copied(), "eoutvar").or(kwargs[1].take());
    kwargs
}

fn positional_override(source: &SourceFile, arg: Option<Node<'_>>, label: &str) -> Option<String> {
    let arg = arg.filter(|a| !is_kwarg(*a))?;
    let src = String::from_utf8_lossy(node_bytes(source, arg)).into_owned();
    Some(format!("{label}: {src}"))
}

fn replacement_args(source: &SourceFile, args: &[Node<'_>]) -> String {
    let kwargs = overridden(source, args, keyword_args(source, args));
    let mut parts = vec![String::from_utf8_lossy(node_bytes(source, args[0])).into_owned()];
    parts.extend(kwargs.into_iter().flatten());
    parts.join(", ")
}

impl Cop for ErbNewArguments {
    fn name(&self) -> &'static str {
        "Lint/ErbNewArguments"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"new"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if !erb_new(source, node) {
            return;
        }
        let args = argument_nodes(node);
        // `ERB.new(str)` or `ERB.new(str, trim_mode: ..., eoutvar: ...)` — fine.
        if args.is_empty() || args.iter().skip(1).all(|a| is_kwarg(*a)) {
            return;
        }
        fix_positional_args(self, source, node, &args, corrections, diagnostics);
    }
}

/// Reports each legacy positional argument (at most the first four).
fn fix_positional_args(
    cop: &ErbNewArguments,
    source: &SourceFile,
    node: Node<'_>,
    args: &[Node<'_>],
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut corrected = false;
    for (i, arg) in args.iter().enumerate().take(args.len().min(4)).skip(1) {
        corrected |= check_arg(
            cop,
            source,
            node,
            i,
            *arg,
            args,
            corrected,
            corrections.as_deref_mut(),
            diagnostics,
        );
    }
}

/// Reports one legacy positional argument; returns whether a correction ran.
#[allow(clippy::too_many_arguments)]
fn check_arg(
    cop: &ErbNewArguments,
    source: &SourceFile,
    node: Node<'_>,
    index: usize,
    arg: Node<'_>,
    args: &[Node<'_>],
    corrected: bool,
    corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    if is_kwarg(arg) {
        return false;
    }
    let (line, col) = source.offset_to_line_col(arg.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        message(index - 1, &String::from_utf8_lossy(node_bytes(source, arg))),
    );
    if corrected || !push_correction(corrections, cop.name(), source, node, args) {
        diagnostics.push(diag);
        return false;
    }
    diag.corrected = true;
    diagnostics.push(diag);
    true
}

/// Replace the argument list with the keyword form (once per call).
fn push_correction(
    corrections: Option<&mut Vec<Correction>>,
    cop_name: &'static str,
    source: &SourceFile,
    node: Node<'_>,
    args: &[Node<'_>],
) -> bool {
    let Some(corr) = corrections else {
        return false;
    };
    corr.push(Correction {
        start: args[0].start_byte(),
        end: args[args.len() - 1].end_byte(),
        replacement: replacement_args(source, args),
        cop_name,
        cop_index: 0,
    });
    let _ = node;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ErbNewArguments, "cops/lint/erb_new_arguments");
}
