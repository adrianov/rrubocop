//! Rails/RenderPlainText — prefer `render plain:` over `render text:`.
//!
//! Reference: rubocop-rails 2.32.0 Rails/RenderPlainText.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RenderPlainText;

const MSG: &str = "Prefer `render plain:` over `render text:`.";

/// Bytes of a literal string node (`None` when interpolated/special parts exist).
fn literal_string_bytes<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Vec<u8>> {
    let mut cur = node.walk();
    let kids: Vec<Node<'_>> = node.named_children(&mut cur).collect();
    if !kids.iter().all(|c| c.kind() == "string_content") {
        return None;
    }
    let mut out = Vec::new();
    for kid in kids {
        out.extend_from_slice(node_bytes(source, kid));
    }
    Some(out)
}

fn hash_pairs<'a>(hash: Node<'a>) -> Vec<Node<'a>> {
    let mut cur = hash.walk();
    hash.named_children(&mut cur)
        .filter(|c| c.kind() == "pair")
        .collect()
}

fn option_pairs(node: Node<'_>) -> Vec<Node<'_>> {
    let mut out = Vec::new();
    for arg in argument_nodes(node) {
        match arg.kind() {
            "pair" => out.push(arg),
            "hash" => out.extend(hash_pairs(arg)),
            _ => {}
        }
    }
    out
}

/// `hash_key_symbol` key text: wrapped symbol or bare keyword bytes.
fn hash_key_symbol_bytes<'a>(source: &'a SourceFile, key: Node<'a>) -> Option<&'a [u8]> {
    let mut cur = key.walk();
    let kids: Vec<Node<'_>> = key.named_children(&mut cur).collect();
    if kids.len() == 1 && matches!(kids[0].kind(), "simple_symbol" | "symbol") {
        node_bytes(source, kids[0]).strip_prefix(b":")
    } else if kids.is_empty() {
        Some(node_bytes(source, key))
    } else {
        None
    }
}

fn pair_key_sym<'a>(source: &'a SourceFile, pair: Node<'a>) -> Option<&'a [u8]> {
    let key = pair.child_by_field_name("key")?;
    match key.kind() {
        "simple_symbol" | "symbol" => node_bytes(source, key).strip_prefix(b":"),
        "hash_key_symbol" => hash_key_symbol_bytes(source, key),
        _ => None,
    }
}

/// `compatible_content_type?`: absent pair defers to `ContentTypeCompatibility`;
/// a literal value must be `text/plain`; anything dynamic is skipped.
fn compatible_content_type(source: &SourceFile, pair: Option<Node<'_>>, config: &CopConfig) -> bool {
    match pair {
        None => !config.get_bool("ContentTypeCompatibility", true),
        Some(pair) => {
            let Some(value) = pair.child_by_field_name("value") else {
                return false;
            };
            literal_string_bytes(source, value).as_deref() == Some(b"text/plain")
        }
    }
}

fn replacement_text(source: &SourceFile, _node: Node<'_>, text_value: Node<'_>, rest: &[Node<'_>]) -> String {
    let value = node_text(source, text_value);
    if rest.is_empty() {
        format!("render plain: {value}")
    } else {
        let rest = rest
            .iter()
            .map(|p| node_text(source, *p))
            .collect::<Vec<_>>()
            .join(", ");
        format!("render plain: {value}, {rest}")
    }
}

/// Option pairs other than `text:` and `content_type:`.
fn remaining_pairs<'a>(
    _source: &'a SourceFile,
    pairs: &[Node<'a>],
    text_pair: Node<'a>,
    content_type: Option<Node<'a>>,
) -> Vec<Node<'a>> {
    pairs
        .iter()
        .filter(|p| **p != text_pair && Some(**p) != content_type)
        .copied()
        .collect()
}

/// Whole-call replacement hit for `render plain: ...`.
fn plain_hit(node: Node<'_>, replacement: String) -> Hit {
    let msg = format!("{MSG}");
    let mut hit = Hit::new(node.start_byte(), node.end_byte(), msg);
    hit.edits
        .push((node.start_byte(), node.end_byte(), replacement));
    hit
}

/// `content_type:` option pair, if present.
fn content_type_pair<'a>(source: &'a SourceFile, pairs: &[Node<'a>]) -> Option<Node<'a>> {
    pairs
        .iter()
        .copied()
        .find(|p| pair_key_sym(source, *p) == Some(b"content_type"))
}

/// Replacement hit for a validated `render plain:` call.
fn plain_replacement_hit(
    source: &SourceFile,
    node: Node<'_>,
    pairs: &[Node<'_>],
    text_pair: Node<'_>,
    content_type: Option<Node<'_>>,
) -> Option<Hit> {
    let text_value = text_pair.child_by_field_name("value")?;
    let rest = remaining_pairs(source, pairs, text_pair, content_type);
    let replacement = replacement_text(source, node, text_value, &rest);
    Some(plain_hit(node, replacement))
}

fn check_render(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let pairs = option_pairs(node);
    if !pairs
        .first()
        .is_some_and(|p| pair_key_sym(source, *p) == Some(b"text"))
    {
        return;
    }
    let content_type = content_type_pair(source, &pairs);
    if !compatible_content_type(source, content_type, config) {
        return;
    }
    let text_pair = pairs[0];
    let Some(hit) = plain_replacement_hit(source, node, &pairs, text_pair, content_type) else {
        return;
    };
    emit_opt(cop, source, Some(hit), diagnostics, corrections);
}

impl Cop for RenderPlainText {
    fn name(&self) -> &'static str {
        "Rails/RenderPlainText"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"render"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_render(self, source, node, config, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RenderPlainText, "cops/rails/render_plain_text");

    #[test]
    fn content_type_compatibility_true_skips_bare_text() {
        let mut config = CopConfig::default();
        config
            .options
            .insert("ContentTypeCompatibility".into(), serde_yml::Value::Bool(false));
        crate::testutil::assert_cop_offenses_full_with_config(
            &RenderPlainText,
            b"render text: 'Ruby!'\n^^^^^^^^^^^^^^^^^^^^ Rails/RenderPlainText: Prefer `render plain:` over `render text:`.\n",
            config,
        );
    }
}
