//! Rails/EnumSyntax — positional arguments over keyword arguments in `enum`.

use tree_sitter::Node;

use super::util::Hit;
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EnumSyntax;

const MSG: &str = "Enum defined with keyword arguments in `{enum}` enum declaration. Use positional arguments instead.";
const MSG_OPTIONS: &str = "Enum defined with deprecated options in `{enum}` enum declaration. Remove the `_` prefix.";

mod pairs;

use pairs::{
    corrected_options, enum_name_literal, enum_name_value, is_underscored_option, keyword_form,
    multiple_enum_definitions, pair_key, pair_value, positional_values,
};

fn keyword_offense(
    source: &SourceFile,
    node: Node<'_>,
    key: Node<'_>,
    values: Node<'_>,
    rest: &[Node<'_>],
) -> Option<Hit> {
    let msg = MSG.replace("{enum}", &enum_name_value(source, key));
    let mut hit = Hit::node(values, msg);
    if !multiple_enum_definitions(source, rest) {
        let replacement = format!(
            "enum {}, {}{}",
            enum_name_literal(source, key),
            node_text(source, values),
            corrected_options(source, rest),
        );
        hit = hit.edit(node.start_byte(), node.end_byte(), replacement);
    }
    Some(hit)
}

fn check_keyword_form(
    source: &SourceFile,
    node: Node<'_>,
    pairs: &[Node<'_>],
    diagnostics: &mut Vec<Hit>,
) {
    for (i, pair) in pairs.iter().enumerate() {
        let Some(key) = pair_key(*pair) else { continue };
        if is_underscored_option(&node_text(source, key)) {
            continue;
        }
        let Some(values) = pair_value(*pair) else { continue };
        // The reference passes `pairs[1..]` from every pair: trailing pairs only.
        let rest: Vec<Node<'_>> = pairs[i + 1..].to_vec();
        if let Some(hit) = keyword_offense(source, node, key, values, &rest) {
            diagnostics.push(hit);
        }
    }
}

/// Trailing pair arguments of a positional `enum` declaration.
fn positional_options<'a>(args: &[Node<'a>]) -> Vec<Node<'a>> {
    args[2..]
        .iter()
        .copied()
        .filter(|a| a.kind() == "pair")
        .collect()
}

fn check_positional_options(
    source: &SourceFile,
    args: &[Node<'_>],
    diagnostics: &mut Vec<Hit>,
) {
    if positional_values(args).is_none() {
        return;
    }
    let options = positional_options(args);
    if options.is_empty() {
        return;
    }
    let enum_name = enum_name_value(source, args[0]);
    let hits: Vec<Hit> = options
        .iter()
        .filter_map(|option| positional_hit(source, enum_name.as_str(), *option))
        .collect();
    diagnostics.extend(hits);
}

/// Untyped `_prefix`-style option rewritten to its bare name.
fn positional_hit(source: &SourceFile, enum_name: &str, option: Node<'_>) -> Option<Hit> {
    let key = pair_key(option)?;
    let key_src = node_text(source, key);
    if !is_underscored_option(&key_src) {
        return None;
    }
    let msg = MSG_OPTIONS.replace("{enum}", enum_name);
    Some(Hit::node(key, msg).edit(
        key.start_byte(),
        key.end_byte(),
        key_src.strip_prefix('_').unwrap_or(&key_src).to_string(),
    ))
}

fn rails_version_ok(config: &CopConfig) -> bool {
    config.get_f64("TargetRailsVersion", 7.0) >= 7.0
}

fn offense(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Vec<Hit> {
    let mut hits = Vec::new();
    if call_receiver(node).is_some() || !rails_version_ok(config) {
        return hits;
    }
    let args = argument_nodes(node);
    if let Some(pairs) = keyword_form(&args) {
        check_keyword_form(source, node, &pairs, &mut hits);
    }
    check_positional_options(source, &args, &mut hits);
    hits
}

impl Cop for EnumSyntax {
    fn name(&self) -> &'static str {
        "Rails/EnumSyntax"
    }

    fn default_severity(&self) -> crate::diagnostic::Severity {
        crate::diagnostic::Severity::Warning
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/app/models/**/*.rb"]
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"enum"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if call_method_name(source, node) != Some(b"enum") {
            return;
        }
        for hit in offense(source, node, config) {
            super::util::emit(self, source, hit, diagnostics, &mut corrections);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EnumSyntax, "cops/rails/enum_syntax");

    fn config_with_rails_version(version: f64) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options.insert(
            "TargetRailsVersion".into(),
            serde_yml::Value::from(version),
        );
        cfg
    }

    #[test]
    fn old_target_rails_version_suppresses() {
        let src = b"enum status: { active: 0 }\n";
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &EnumSyntax,
            src,
            config_with_rails_version(6.1),
        );
    }

    #[test]
    fn current_target_rails_version_reports() {
        let src = b"enum status: { active: 0 }\n# rrubocop-expect: 1:13 Rails/EnumSyntax: Enum defined with keyword arguments in `status` enum declaration. Use positional arguments instead.\n";
        crate::testutil::assert_cop_offenses_full_with_config(
            &EnumSyntax,
            src,
            config_with_rails_version(7.0),
        );
    }
}
