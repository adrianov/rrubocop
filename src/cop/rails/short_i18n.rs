//! Rails/ShortI18n — use `t`/`l` instead of `translate`/`localize`.
//!
//! Reference: rubocop-rails 2.32.0 Rails/ShortI18n.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver, is_const_named};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ShortI18n;

const PREFERRED_METHODS: [(&[u8], &str); 2] = [(b"translate", "t"), (b"localize", "l")];

/// Short-form target: `I18n.translate` always, unqualified only when aggressive.
fn reportable_call<'a>(
    source: &SourceFile,
    node: Node<'a>,
    method: &[u8],
    conservative: bool,
) -> Option<(&'static str, Node<'a>)> {
    let Some((_, good)) = PREFERRED_METHODS.iter().find(|(bad, _)| *bad == method) else {
        return None;
    };
    let receiver = call_receiver(node);
    if conservative && receiver.is_none() {
        return None;
    }
    if let Some(recv) = receiver {
        if !is_const_named(source, recv, b"I18n") {
            return None;
        }
    }
    let method_node = node.child_by_field_name("method")?;
    Some((good, method_node))
}

fn check_call(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(method) = call_method_name(source, node) else {
        return;
    };
    let conservative = config.get_str("EnforcedStyle", "conservative") != "aggressive";
    let Some((good, method_node)) = reportable_call(source, node, method, conservative) else {
        return;
    };
    let bad = String::from_utf8_lossy(method).into_owned();
    let msg = format!("Use `{good}` instead of `{bad}`.");
    let (start, end) = (method_node.start_byte(), method_node.end_byte());
    let mut hit = Hit::new(start, end, msg);
    hit.edits.push((start, end, (*good).to_string()));
    emit_opt(cop, source, Some(hit), diagnostics, corrections);
}

impl Cop for ShortI18n {
    fn name(&self) -> &'static str {
        "Rails/ShortI18n"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"translate", b"localize"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_call(self, source, node, config, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ShortI18n, "cops/rails/short_i18n");

    #[test]
    fn aggressive_flags_bare_calls() {
        let mut config = CopConfig::default();
        config
            .options
            .insert("EnforcedStyle".into(), serde_yml::Value::String("aggressive".into()));
        crate::testutil::assert_cop_offenses_full_with_config(
            &ShortI18n,
            b"translate :key\n^^^^^^^^^^^^^^ Rails/ShortI18n: Use `t` instead of `translate`.\nlocalize Time.now\n^^^^^^^^^^^^^^^^ Rails/ShortI18n: Use `l` instead of `localize`.\n",
            config,
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &ShortI18n,
            b"translate :key\nlocalize Time.now\n",
            CopConfig::default(),
        );
    }
}
