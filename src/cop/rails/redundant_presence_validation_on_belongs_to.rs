//! Rails/RedundantPresenceValidationOnBelongsTo — `belongs_to` is required by
//! default, so an explicit presence validation is redundant.
//!
//! Reference: rubocop-rails 2.32.0 Rails/RedundantPresenceValidationOnBelongsTo.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantPresenceValidationOnBelongsTo;

mod belongs_to;
mod removal;

const NON_VALIDATION_OPTIONS: [&str; 6] =
    ["if", "unless", "on", "allow_blank", "allow_nil", "strict"];

/// `:sym` / `:"sym"` value text without the leading colon.
pub(super) fn symbol_value<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    let text = node_bytes(source, node);
    let value = text.strip_prefix(b":")?;
    std::str::from_utf8(value).ok()
}

pub(super) fn pair_key_sym<'a>(source: &'a SourceFile, pair: Node<'a>) -> Option<&'a str> {
    let key = pair.child_by_field_name("key")?;
    match key.kind() {
        "simple_symbol" | "symbol" => symbol_value(source, key),
        "hash_key_symbol" => {
            let mut cur = key.walk();
            let kids: Vec<Node<'_>> = key.named_children(&mut cur).collect();
            if kids.len() == 1 && matches!(kids[0].kind(), "simple_symbol" | "symbol") {
                symbol_value(source, kids[0])
            } else if kids.is_empty() {
                std::str::from_utf8(node_bytes(source, key)).ok()
            } else {
                None
            }
        }
        _ => None,
    }
}

pub(super) fn pair_value<'a>(_source: &'a SourceFile, pair: Node<'a>) -> Option<Node<'a>> {
    pair.child_by_field_name("value")
}

fn value_kind(source: &SourceFile, pair: Node<'_>) -> Option<&'static str> {
    let kind = pair_value(source, pair)?.kind();
    Some(match kind {
        "true" => "true",
        "constant" | "scope_resolution" => "const",
        _ => return None,
    })
}

pub(super) fn hash_pairs<'a>(hash: Node<'a>) -> Vec<Node<'a>> {
    let mut cur = hash.walk();
    hash.named_children(&mut cur)
        .filter(|c| c.kind() == "pair")
        .collect()
}

struct Parsed<'a> {
    keys: Vec<(&'a str, Node<'a>)>,
    pairs: Vec<Node<'a>>,
    presence: Node<'a>,
}

/// Leading key symbols followed by option pairs from `validates` args.
fn classified_args<'a>(
    source: &'a SourceFile,
    args: &[Node<'a>],
) -> Option<(Vec<(&'a str, Node<'a>)>, Vec<Node<'a>>)> {
    let mut keys: Vec<(&'a str, Node<'a>)> = Vec::new();
    let mut pairs: Vec<Node<'a>> = Vec::new();
    let mut seen_pair = false;
    for arg in args.iter().copied() {
        match arg.kind() {
            "simple_symbol" | "symbol" if !seen_pair => {
                keys.push((symbol_value(source, arg)?, arg));
            }
            "pair" => {
                seen_pair = true;
                pairs.push(arg);
            }
            "hash" => {
                seen_pair = true;
                pairs.extend(hash_pairs(arg));
            }
            _ => return None,
        }
    }
    Some((keys, pairs))
}

/// `presence_validation?`: `validates (:key)+, <presence: true, no strict/if/unless>`
fn parse_validates<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Parsed<'a>> {
    let args = argument_nodes(node);
    let (keys, pairs) = classified_args(source, &args)?;
    if keys.is_empty() || pairs.is_empty() {
        return None;
    }
    let presence = presence_pair(source, &pairs)?;
    if has_disallowed_option(source, &pairs) {
        return None;
    }
    Some(Parsed {
        keys,
        pairs,
        presence,
    })
}

/// The `presence: true` option pair among `pairs`.
fn presence_pair<'a>(source: &'a SourceFile, pairs: &[Node<'a>]) -> Option<Node<'a>> {
    pairs.iter().copied().find(|p| {
        pair_key_sym(source, *p) == Some("presence") && value_kind(source, *p) == Some("true")
    })
}

/// No valued `strict:` and no conditional options allowed alongside presence.
fn has_disallowed_option(source: &SourceFile, pairs: &[Node<'_>]) -> bool {
    pairs.iter().any(|pair| {
        matches!(pair_key_sym(source, *pair), Some("strict") if value_kind(source, *pair).is_some())
            || matches!(pair_key_sym(source, *pair), Some("if") | Some("unless"))
    })
}

fn message_for(keys: &[&str]) -> String {
    let display = keys
        .iter()
        .map(|k| format!("`{k}`"))
        .collect::<Vec<_>>()
        .join("/");
    format!("Remove explicit presence validation for {display}.")
}

/// `validates` call eligible for reporting: parseable, options removable.
fn reportable_validates<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Parsed<'a>> {
    let parsed = parse_validates(source, node)?;
    // Removing presence must not leave only non-validation options behind.
    let used: Vec<&str> = parsed
        .pairs
        .iter()
        .copied()
        .filter_map(|p| pair_key_sym(source, p))
        .collect();
    let remaining = used
        .iter()
        .any(|k| *k != "presence" && !NON_VALIDATION_OPTIONS.contains(k));
    if !remaining && parsed.pairs.len() > 1 {
        return None;
    }
    Some(parsed)
}

/// Keys backed by a required `belongs_to` in the same body.
fn matched_keys<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    keys: &[(&'a str, Node<'a>)],
) -> Vec<&'a str> {
    let Some(body) = node.parent().filter(|p| p.kind() == "body_statement") else {
        return Vec::new();
    };
    keys.iter()
        .filter(|(k, _)| {
            belongs_to::belongs_to_for(source, body, k)
                .is_some_and(|bt| !belongs_to::is_optional(source, bt))
        })
        .map(|(k, _)| *k)
        .collect()
}

fn check_validates(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(parsed) = reportable_validates(source, node) else {
        return;
    };
    let matched = matched_keys(source, node, &parsed.keys);
    if matched.is_empty() {
        return;
    }
    let msg = message_for(&matched);
    let presence = parsed.presence;
    let mut hit = Hit::new(presence.start_byte(), presence.end_byte(), msg);
    removal::push_edits(
        source,
        &mut hit,
        node,
        &parsed.keys,
        &matched,
        &parsed.pairs,
        presence,
    );
    emit_opt(cop, source, Some(hit), diagnostics, corrections);
}

impl Cop for RedundantPresenceValidationOnBelongsTo {
    fn name(&self) -> &'static str {
        "Rails/RedundantPresenceValidationOnBelongsTo"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"validates"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_validates(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RedundantPresenceValidationOnBelongsTo,
        "cops/rails/redundant_presence_validation_on_belongs_to"
    );
}
