//! Style/HashConversion — `Hash[...]` → `to_h` / literal hash.

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use matchers::{bare_zip, has_parens, hash_bracket, inside_ignored_subtree, needs_parens};

mod matchers;

pub struct HashConversion;

/// A confirmed `Hash[...]` node with its args and source position.
struct HashBracket<'a> {
    node: Node<'a>,
    args: Vec<Node<'a>>,
    line: usize,
    col: usize,
}

const MSG_TO_H: &str = "Prefer ary.to_h to Hash[ary].";
const MSG_LITERAL_MULTI_ARG: &str = "Prefer literal hash to Hash[arg1, arg2, ...].";
const MSG_LITERAL_HASH_ARG: &str = "Prefer literal hash to Hash[key: value, ...].";
const MSG_SPLAT: &str = "Prefer array_of_pairs.to_h to Hash[*array].";

fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

fn args_to_hash(args: &[Node<'_>], source: &SourceFile) -> String {
    let mut content = String::new();
    for pair in args.chunks(2) {
        if !content.is_empty() {
            content.push_str(", ");
        }
        content.push_str(&text(source, pair[0]));
        content.push_str(" => ");
        content.push_str(&text(source, pair[1]));
    }
    format!("{{{content}}}")
}

impl Cop for HashConversion {
    fn name(&self) -> &'static str {
        "Style/HashConversion"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["element_reference", "call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"[]"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(hb) = hash_bracket_hit(source, node) else {
            return;
        };
        // An enclosing `Hash[ary]` already reported; RuboCop ignores the subtree.
        if inside_ignored_subtree(source, node) {
            return;
        }
        // Bare pairs inside Hash[...] parse as one hash argument
        // (`Hash[key: 1, other: 2]` → `register_offense_for_hash`).
        if node.kind() == "element_reference"
            && !hb.args.is_empty()
            && hb.args.iter().all(|a| a.kind() == "pair")
        {
            report_hash_arg(self, source, &hb, corrections, diagnostics);
            return;
        }
        if hb.args.len() == 1 {
            report_single(self, source, &hb, config, corrections.as_deref_mut(), diagnostics);
        } else {
            report_multi(self, source, &hb, corrections.as_deref_mut(), diagnostics);
        }
    }
}

/// `Hash[...]` hit with its args and source position.
fn hash_bracket_hit<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<HashBracket<'a>> {
    let args = hash_bracket(source, node)?;
    let (line, col) = source.offset_to_line_col(node.start_byte());
    Some(HashBracket { node, args, line, col })
}

/// `Hash[key: 1, other: 2]` — bare pairs become a literal hash in braces.
fn report_hash_arg(
    cop: &HashConversion,
    source: &SourceFile,
    hb: &HashBracket<'_>,
    corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut diag = cop.diagnostic(source, hb.line, hb.col, MSG_LITERAL_HASH_ARG.to_string());
    if let Some(corr) = corrections {
        let last = hb.args[hb.args.len() - 1];
        corr.push(Correction {
            start: hb.node.start_byte(),
            end: hb.node.end_byte(),
            replacement: format!(
                "{{{}}}",
                String::from_utf8_lossy(
                    &source.as_bytes()[hb.args[0].start_byte()..last.end_byte()]
                )
            ),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// `Hash[a, b, c, d]` — even count becomes a literal hash, odd count offense only.
fn report_multi(
    cop: &HashConversion,
    source: &SourceFile,
    hb: &HashBracket<'_>,
    corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut diag = cop.diagnostic(source, hb.line, hb.col, MSG_LITERAL_MULTI_ARG.to_string());
    if hb.args.len() % 2 == 0 && !hb.args.is_empty() {
        if let Some(corr) = corrections {
            corr.push(Correction {
                start: hb.node.start_byte(),
                end: hb.node.end_byte(),
                replacement: args_to_hash(&hb.args, source),
                cop_name: cop.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
    }
    diagnostics.push(diag);
}

fn report_single(
    cop: &HashConversion,
    source: &SourceFile,
    hb: &HashBracket<'_>,
    config: &CopConfig,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let first = hb.args[0];
    let Some((message, replacement)) = single_fix(source, first, config) else {
        return;
    };
    let mut diag = cop.diagnostic(source, hb.line, hb.col, message.to_string());
    if let (Some(corr), Some(repl)) = (corrections.as_deref_mut(), replacement) {
        if bare_zip(source, first) {
            zip_to_zip_empty(first, corr);
        } else {
            corr.push(Correction {
                start: hb.node.start_byte(),
                end: hb.node.end_byte(),
                replacement: repl,
                cop_name: "Style/HashConversion",
                cop_index: 0,
            });
        }
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// (message, replacement) for a single-arg `Hash[...]`; None leaves it alone.
fn single_fix(
    source: &SourceFile,
    first: Node<'_>,
    config: &CopConfig,
) -> Option<(&'static str, Option<String>)> {
    if first.kind() == "hash" {
        return Some((MSG_LITERAL_HASH_ARG, Some(format!("{{{}}}", text(source, first)))));
    }
    if first.kind() == "splat_argument" {
        return splat_offense(config);
    }
    non_splat_fix(source, first)
}

/// Splat is allowed (quiet) by default; flagged only when disabled.
fn splat_offense(config: &CopConfig) -> Option<(&'static str, Option<String>)> {
    (!config.get_bool("AllowSplatArgument", true)).then(|| (MSG_SPLAT, None))
}

/// `a.zip` stays as `zip([])`; anything else becomes `.to_h`.
fn non_splat_fix(source: &SourceFile, first: Node<'_>) -> Option<(&'static str, Option<String>)> {
    if bare_zip(source, first) {
        return Some((MSG_TO_H, None));
    }
    let mut replacement = text(source, first);
    if needs_parens(source, first) {
        replacement = format!("({replacement})");
    }
    replacement.push_str(".to_h");
    Some((MSG_TO_H, Some(replacement)))
}

/// `Hash[a.zip]` → `Hash[a.zip([])]`.
fn zip_to_zip_empty(zip: Node<'_>, corr: &mut Vec<Correction>) {
    if has_parens(zip) {
        corr.push(Correction {
            start: zip.end_byte() - 1,
            end: zip.end_byte() - 1,
            replacement: "[]".into(),
            cop_name: "Style/HashConversion",
            cop_index: 0,
        });
    } else {
        corr.push(Correction {
            start: zip.end_byte(),
            end: zip.end_byte(),
            replacement: "([])".into(),
            cop_name: "Style/HashConversion",
            cop_index: 0,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HashConversion, "cops/style/hash_conversion");

    #[test]
    fn splat_arg_allowed_by_default() {
        crate::testutil::assert_cop_no_offenses_full(&HashConversion, b"Hash[*ary]\n");
    }

    #[test]
    fn splat_arg_flagged_when_disallowed() {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("AllowSplatArgument".into(), serde_yml::Value::from(false));
        crate::testutil::assert_cop_offenses_full_with_config(
            &HashConversion,
            b"Hash[*ary]\n^^^^^^^^^^ Style/HashConversion: Prefer array_of_pairs.to_h to Hash[*array].\n",
            cfg,
        );
    }
}
