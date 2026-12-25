//! Style/FetchEnvVar — `ENV.fetch` instead of `ENV[]`.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/fetch_env_var.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod condition;
mod helpers;
mod usage;

use helpers::{allowed_var, env_bracket, fetch_msg, new_code};
use usage::allowable_use;

pub struct FetchEnvVar;

impl Cop for FetchEnvVar {
    fn name(&self) -> &'static str {
        "Style/FetchEnvVar"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["element_reference"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(name) = env_bracket(source, node) else {
            return;
        };
        if allowed_var(source, config, name) || allowable_use(source, node) {
            return;
        }
        report(self, source, node, name, config, corrections, diagnostics);
    }
}

/// Diagnostic + `ENV.fetch` replacement for a flagged `ENV[...]`.
fn report(
    cop: &FetchEnvVar,
    source: &SourceFile,
    node: Node<'_>,
    name: Node<'_>,
    config: &CopConfig,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let default_to_nil = config.get_bool("DefaultToNil", true);
    let key = String::from_utf8_lossy(node_bytes(source, name));
    let msg = fetch_msg(default_to_nil, &key);
    let start = node.start_byte();
    let end = node.end_byte();
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = end - start;
    if push_replace(
        &mut corrections,
        start,
        end,
        new_code(source, name, default_to_nil),
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FetchEnvVar, "cops/style/fetch_env_var");

    fn config(key: &str, value: serde_yml::Value) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options.insert(key.into(), value);
        cfg
    }

    #[test]
    fn default_to_nil_false_message() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &FetchEnvVar,
            b"ENV['X']\n^^^^^^^^ Style/FetchEnvVar: Use `ENV.fetch('X')` instead of `ENV['X']`.\n",
            config("DefaultToNil", serde_yml::Value::from(false)),
        );
    }

    #[test]
    fn allowed_vars_skipped() {
        let cfg = config(
            "AllowedVars",
            serde_yml::Value::from(vec!["ALLOWED".to_string()]),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &FetchEnvVar,
            b"ENV['ALLOWED']\n",
            cfg,
        );
    }
}
