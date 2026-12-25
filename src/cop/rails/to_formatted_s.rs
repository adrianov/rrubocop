//! Rails/ToFormattedS — consistent `to_fs` / `to_formatted_s` usage.
//!
//! Reference: rubocop-rails 2.32.0 Rails/ToFormattedS.
//! Default EnforcedStyle: `to_fs` (Rails 7.0+ preferred spelling).

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ToFormattedS;

fn rails_ok(config: &CopConfig) -> bool {
    config.get_f64("TargetRailsVersion", 7.0) >= 7.0
}

fn offense(source: &SourceFile, node: Node<'_>, style: &str) -> Option<Hit> {
    let method = method_node(node)?;
    let name = node_bytes(source, method);
    if name == style.as_bytes() {
        return None;
    }
    Some(
        Hit::new(method.start_byte(), method.end_byte(), format!("Use `{style}` instead."))
            .edit(method.start_byte(), method.end_byte(), style),
    )
}

impl Cop for ToFormattedS {
    fn name(&self) -> &'static str {
        "Rails/ToFormattedS"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to_formatted_s", b"to_fs"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !rails_ok(config) {
            return;
        }
        let style = config.get_str("EnforcedStyle", "to_fs");
        emit_opt(
            self,
            source,
            offense(source, node, style),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ToFormattedS, "cops/rails/to_formatted_s");

    #[test]
    fn formatted_s_style_prefers_to_formatted_s() {
        let mut config = CopConfig::default();
        config
            .options
            .insert("EnforcedStyle".into(), serde_yml::Value::String("to_formatted_s".into()));
        config
            .options
            .insert("TargetRailsVersion".into(), serde_yml::Value::from(7.0));
        crate::testutil::assert_cop_offenses_full_with_config(
            &ToFormattedS,
            b"time.to_fs(:db)\n     ^^^^^ Rails/ToFormattedS: Use `to_formatted_s` instead.\ntime.to_formatted_s(:db)\n",
            config,
        );
    }

    #[test]
    fn disabled_below_rails_7() {
        let mut config = CopConfig::default();
        config.options.insert("TargetRailsVersion".into(), serde_yml::Value::from(6.1));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &ToFormattedS,
            b"time.to_formatted_s(:db)\n",
            config,
        );
    }
}
