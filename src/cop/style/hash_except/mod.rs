//! Style/HashExcept — `reject { |k, v| k == :bar }` → `except(:bar)`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, method_node, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod analysis;
mod keys;

use analysis::{is_filter_method, matching_body};
use keys::except_key_source;

pub struct HashExcept;

fn bytes_of<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    &source.as_bytes()[node.start_byte()..node.end_byte()]
}

/// The block's exactly-two identifier parameter names, or None.
fn two_params<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<(Vec<u8>, Vec<u8>)> {
    let mut names = param_identifiers(source, block);
    let key = names.next()?;
    let value = names.next()?;
    names.next().is_none().then_some((key, value))
}

/// The block's identifier parameter names.
fn param_identifiers<'a>(
    source: &'a SourceFile,
    block: Node<'a>,
) -> impl Iterator<Item = Vec<u8>> + 'a {
    let params = block.child_by_field_name("parameters");
    let children = params.into_iter().flat_map(|p| {
        let mut cur = p.walk();
        p.named_children(&mut cur)
            .filter(|a| a.kind() == "identifier")
            .collect::<Vec<_>>()
    });
    children.map(move |a| bytes_of(source, a).to_vec())
}

struct Analysis<'a> {
    call: Node<'a>,
    block: Node<'a>,
    key_source: String,
}

fn analyze<'a>(
    source: &'a SourceFile,
    block: Node<'a>,
    config: &CopConfig,
) -> Option<Analysis<'a>> {
    let call = call_parent(block)?;
    let method = call_method_name(source, call)?;
    if !is_filter_method(method) {
        return None;
    }
    let (key, value) = two_params(source, block)?;
    let body = body_stmt(block)?;
    let matched = matching_body(source, body, &key, &value, method, false, config)?;
    let key_src = except_key_source(source, &matched, &key)?;
    Some(Analysis { call, block, key_source: key_src })
}

/// The filtering call owning the block (block node is a field of its call).
fn call_parent<'a>(block: Node<'a>) -> Option<Node<'a>> {
    let call = block.parent()?;
    matches!(call.kind(), "call" | "command" | "command_call").then_some(call)
}

/// The block body's first non-comment statement.
fn body_stmt<'a>(block: Node<'a>) -> Option<Node<'a>> {
    let wrapper = block.child_by_field_name("body")?;
    wrapper
        .named_children(&mut wrapper.walk())
        .find(|c| !matches!(c.kind(), "comment"))
}

impl Cop for HashExcept {
    fn name(&self) -> &'static str {
        "Style/HashExcept"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        // Reference minimum_target_ruby_version 3.0; assume current Ruby unless set.
        if config.get_f64("TargetRubyVersion", 4.0) < 3.0 {
            return;
        }
        let Some(analysis) = analyze(source, node, config) else {
            return;
        };
        report(self, source, analysis, diagnostics, corrections);
    }
}

fn report(
    cop: &HashExcept,
    source: &SourceFile,
    analysis: Analysis<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let Some(selector) = method_node(analysis.call) else {
        return;
    };
    let preferred = format!("except({})", analysis.key_source);
    let message = format!("Use `{preferred}` instead.");
    let (line, col) = source.offset_to_line_col(selector.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message);
    if push_replace(
        &mut corrections,
        selector.start_byte(),
        analysis.block.end_byte(),
        preferred,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HashExcept, "cops/style/hash_except");

    fn as_extensions(enabled: bool) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options.insert(
            "ActiveSupportExtensionsEnabled".into(),
            serde_yml::Value::from(enabled),
        );
        cfg
    }

    #[test]
    fn active_support_methods_flag_when_enabled() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &HashExcept,
            b"{foo: 1, bar: 2}.reject { |k, v| !%i[bar].exclude?(k) }\n                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashExcept: Use `except(:bar)` instead.\n{foo: 1, bar: 2}.reject { |k, v| k.in?(%i[bar]) }\n                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashExcept: Use `except(:bar)` instead.\n",
            as_extensions(true),
        );
    }

    #[test]
    fn active_support_methods_quiet_when_disabled() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &HashExcept,
            b"{foo: 1, bar: 2}.reject { |k, v| !%i[bar].exclude?(k) }\n{foo: 1, bar: 2}.select { |k, v| k.in?(%i[bar]) }\n",
            as_extensions(false),
        );
    }

    #[test]
    fn target_ruby_below_3_disables_cop() {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("TargetRubyVersion".into(), serde_yml::Value::from(2.7));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &HashExcept,
            b"{foo: 1, bar: 2}.reject { |k, v| k == :bar }\n",
            cfg,
        );
    }
}
