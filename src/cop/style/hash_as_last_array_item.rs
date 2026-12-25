//! Style/HashAsLastArrayItem — braces around a hash literal as last array item.

use tree_sitter::Node;

use crate::cop::shared::named_kids;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct HashAsLastArrayItem;

fn named_items(node: Node<'_>) -> Vec<Node<'_>> {
    named_kids(node)
        .into_iter()
        .filter(|c| c.kind() != "comment")
        .collect()
}

fn has_braces(hash: Node<'_>) -> bool {
    let mut cur = hash.walk();
    hash.children(&mut cur).any(|c| !c.is_named() && c.kind() == "{")
}

impl Cop for HashAsLastArrayItem {
    fn name(&self) -> &'static str {
        "Style/HashAsLastArrayItem"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        // Bare trailing pairs (`[1, 2, one: 1]`) live directly in the array
        // node — tree-sitter does not wrap them in a hash.
        &["hash", "array"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        // Bare trailing pairs (`[1, 2, one: 1]`) are checked at the array level.
        if node.kind() == "array" {
            check_bare_pair_tail(self, source, node, config, diagnostics, corrections);
            return;
        }
        // `{**h, a: 1}` — leading kw-splat hashes are ignored.
        if named_items(node).first().is_some_and(|c| c.kind() == "hash_splat_argument") {
            return;
        }
        let Some(parent) = node.parent() else {
            return;
        };
        if parent.kind() != "array" {
            return;
        }
        if ignored_context(parent, node) {
            return;
        }
        let braces = config.get_str("EnforcedStyle", "braces") == "braces";
        if braces {
            report_wrap(self, source, node, corrections, diagnostics);
        } else {
            report_omit(self, source, parent, node, corrections, diagnostics);
        }
    }
}

/// Arrays where every item is a hash are ignored; the hash must be last.
fn ignored_context(parent: Node<'_>, node: Node<'_>) -> bool {
    let items = named_items(parent);
    items.iter().all(|c| c.kind() == "hash")
        || items.last().map(|c| c.id()) != Some(node.id())
}

/// `braces` style: wrap the unbraced trailing hash in `{` and `}`.
fn report_wrap(
    cop: &HashAsLastArrayItem,
    source: &SourceFile,
    node: Node<'_>,
    corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if has_braces(node) {
        return;
    }
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, "Wrap hash in `{` and `}`.".to_string());
    if let Some(corr) = corrections {
        corr.push(Correction {
            start: node.start_byte(),
            end: node.start_byte(),
            replacement: "{".into(),
            cop_name: cop.name(),
            cop_index: 0,
        });
        corr.push(Correction {
            start: node.end_byte(),
            end: node.end_byte(),
            replacement: "}".into(),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// `no_braces` style: drop the braces around the trailing hash.
fn report_omit(
    cop: &HashAsLastArrayItem,
    source: &SourceFile,
    parent: Node<'_>,
    node: Node<'_>,
    corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if !has_braces(node) || named_items(node).is_empty() {
        return;
    }
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, "Omit the braces around the hash.".to_string());
    if let Some(corr) = corrections {
        strip_braces(node, corr, cop.name());
        remove_trailing_comma(source, parent, node, corr);
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// Delete the `{` and `}` characters around the hash.
fn strip_braces(node: Node<'_>, corr: &mut Vec<Correction>, cop_name: &'static str) {
    corr.push(Correction {
        start: node.start_byte(),
        end: node.start_byte() + 1,
        replacement: String::new(),
        cop_name,
        cop_index: 0,
    });
    corr.push(Correction {
        start: node.end_byte() - 1,
        end: node.end_byte(),
        replacement: String::new(),
        cop_name,
        cop_index: 0,
    });
}

/// `[1, {a: 1},]` — drop the trailing comma left behind after unbracing.
fn remove_trailing_comma(
    source: &SourceFile,
    parent: Node<'_>,
    hash: Node<'_>,
    corr: &mut Vec<Correction>,
) {
    let mut idx = hash.end_byte();
    let bytes = source.as_bytes();
    while idx < parent.end_byte() && bytes[idx].is_ascii_whitespace() {
        idx += 1;
    }
    if idx < bytes.len() && bytes[idx] == b',' {
        corr.push(Correction {
            start: idx,
            end: idx + 1,
            replacement: String::new(),
            cop_name: "Style/HashAsLastArrayItem",
            cop_index: 0,
        });
    }
}

/// `[1, 2, one: 1]` — trailing bare pairs behave like an unbraced trailing hash.
fn check_bare_pair_tail(
    cop: &HashAsLastArrayItem,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let items = named_items(node);
    let mut start = items.len();
    while start > 0 && items[start - 1].kind() == "pair" {
        start -= 1;
    }
    // No trailing pairs, or pairs make up every item (RuboCop sees one hash).
    if start == items.len() || start == 0 {
        return;
    }
    if config.get_str("EnforcedStyle", "braces") == "braces" {
        report_bare_wrap(cop, source, &items, start, corrections, diagnostics);
    }
}

/// Braces style over a bare-pair tail: wrap from the first pair to the last.
fn report_bare_wrap(
    cop: &HashAsLastArrayItem,
    source: &SourceFile,
    items: &[Node<'_>],
    start: usize,
    corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let anchor = items[start];
    let last = items[items.len() - 1];
    let (line, col) = source.offset_to_line_col(anchor.start_byte());
    let mut diag = cop.diagnostic(source, line, col, "Wrap hash in `{` and `}`.".to_string());
    if let Some(corr) = corrections {
        wrap_bare_pairs(anchor, last, corr, cop.name());
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// `{ ` before the first pair, ` }` after the last.
fn wrap_bare_pairs(
    anchor: Node<'_>,
    last: Node<'_>,
    corr: &mut Vec<Correction>,
    cop_name: &'static str,
) {
    corr.push(Correction {
        start: anchor.start_byte(),
        end: anchor.start_byte(),
        replacement: "{ ".into(),
        cop_name,
        cop_index: 0,
    });
    corr.push(Correction {
        start: last.end_byte(),
        end: last.end_byte(),
        replacement: " }".into(),
        cop_name,
        cop_index: 0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HashAsLastArrayItem, "cops/style/hash_as_last_array_item");

    fn style(name: &str) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("EnforcedStyle".into(), serde_yml::Value::from(name));
        cfg
    }

    #[test]
    fn no_braces_style_flags_braced_hash() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &HashAsLastArrayItem,
            b"[1, 2, { one: 1 }]\n       ^^^^^^^^^^^^^ Style/HashAsLastArrayItem: Omit the braces around the hash.\n",
            style("no_braces"),
        );
    }

    #[test]
    fn no_braces_style_allows_bare_hash() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &HashAsLastArrayItem,
            b"[1, 2, one: 1]\n[{ a: 1 }, { b: 2 }]\n",
            style("no_braces"),
        );
    }
}
