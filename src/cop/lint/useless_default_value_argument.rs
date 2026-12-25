//! Lint/UselessDefaultValueArgument — default value on `fetch`/`Array.new`
//! with a block is dead.
//!
//! Reference: rubocop 1.77.0 lib/rubocop/cop/lint/useless_default_value_argument.rb

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct UselessDefaultValueArgument;

const MSG: &str = "Block supersedes default value argument.";

fn positional_args(node: Node<'_>) -> Vec<Node<'_>> {
    let Some(args) = node.child_by_field_name("arguments") else {
        return Vec::new();
    };
    let mut cur = args.walk();
    args.named_children(&mut cur)
        .filter(|c| c.kind() != "block_argument")
        .collect()
}

/// `(const {nil? cbase} :Array)`.
fn array_new_receiver(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(receiver) = call_receiver(node) else {
        return false;
    };
    matches!(receiver.kind(), "constant" | "scope_resolution")
        && matches!(node_bytes(source, receiver), b"Array" | b"::Array")
}


/// Remove `, default_value`: from the end of the previous argument.
fn report_superseded_default(
    cop: &UselessDefaultValueArgument,
    source: &SourceFile,
    node: Node<'_>,
    default: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(default.start_byte());
    let mut diag = superseded_diag(cop, source, default, line, col);
    let prev_end = positional_args(node)
        .first()
        .map_or(default.start_byte(), |a| a.end_byte());
    diag.corrected = push_replace(&mut corrections, prev_end, default.end_byte(), "", cop.name());
    diagnostics.push(diag);
}

fn superseded_diag(
    cop: &UselessDefaultValueArgument,
    source: &SourceFile,
    default: Node<'_>,
    line: usize,
    col: usize,
) -> Diagnostic {
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = default.end_byte() - default.start_byte();
    diag.correctable = true;
    diag
}


fn allowed_receivers(config: &CopConfig) -> Vec<String> {
    config
        .options
        .get("AllowedReceivers")
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

fn receiver_text<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a str> {
    let receiver = call_receiver(node)?;
    let bytes = &source.as_bytes()[receiver.start_byte()..receiver.end_byte()];
    Some(std::str::from_utf8(bytes).ok()?)
}

fn receiver_allowed(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    let Some(text) = receiver_text(source, node) else {
        return false;
    };
    allowed_receivers(config).iter().any(|a| a == text)
}

/// Default value that `hash_without_braces?` accepts (kwargs / `**` hash):
/// implicit kwargs are `pair`, `**kw` is `hash_splat_argument`.
fn hash_without_braces(default: Node<'_>) -> bool {
    matches!(default.kind(), "pair" | "hash_splat_argument")
}

fn applies<'a>(source: &SourceFile, node: Node<'a>, config: &CopConfig) -> Option<Node<'a>> {
    call_receiver(node)?;
    let method = call_method_name(source, node)?;
    let args = positional_args(node);
    let is_target = match method {
        b"fetch" => args.len() == 2,
        b"new" => array_new_receiver(source, node) && args.len() == 2,
        _ => false,
    };
    if !is_target {
        return None;
    }
    if receiver_allowed(source, node, config) {
        return None;
    }
    let default = args[1];
    if hash_without_braces(default) {
        return None;
    }
    Some(default)
}

impl Cop for UselessDefaultValueArgument {
    fn name(&self) -> &'static str {
        "Lint/UselessDefaultValueArgument"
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
        &[b"fetch", b"new"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if node.child_by_field_name("block").is_none() {
            return;
        }
        let Some(default) = applies(source, node, config) else {
            return;
        };
        report_superseded_default(self, source, node, default, diagnostics, corrections.as_deref_mut());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{
        assert_cop_no_offenses_full_with_config, assert_cop_offenses_full_with_config,
    };

    crate::cop_fixture_tests!(UselessDefaultValueArgument, "cops/lint/useless_default_value_argument");

    fn config_with_allowed_receivers(receivers: &[&str]) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options.insert(
            "AllowedReceivers".into(),
            serde_yml::Value::from(receivers.to_vec()),
        );
        cfg
    }

    #[test]
    fn allowed_receivers_config_suppresses_only_listed_receivers() {
        // Allowed receivers suppress even default-value calls; other
        // receivers still report.
        let src = b"Rails.cache.fetch(name, options) { block }\ndo_something.fetch(key, default_value) { block }\n                        ^^^^^^^^^^^^^ Lint/UselessDefaultValueArgument: Block supersedes default value argument.\n";
        assert_cop_offenses_full_with_config(
            &UselessDefaultValueArgument,
            src,
            config_with_allowed_receivers(&["Rails.cache"]),
        );
    }

    #[test]
    fn default_config_has_no_allowed_receivers() {
        let src = b"Rails.cache.fetch(name, options) { block }\n                        ^^^^^^^^^^^^^ Lint/UselessDefaultValueArgument: Block supersedes default value argument.\n";
        assert_cop_offenses_full_with_config(
            &UselessDefaultValueArgument,
            src,
            CopConfig::default(),
        );
    }

    #[test]
    fn allowed_receiver_call_is_suppressed() {
        assert_cop_no_offenses_full_with_config(
            &UselessDefaultValueArgument,
            b"Rails.cache.fetch(name, options) { block }\n",
            config_with_allowed_receivers(&["Rails.cache"]),
        );
    }
}
