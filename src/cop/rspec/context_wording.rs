//! RSpec/ContextWording — `context` docstring must match allowed prefixes/patterns.

use regex::Regex;
use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, string_lit_text};
use crate::cop::shared::argument_nodes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ContextWording;

const DEFAULT_PREFIXES: &[&str] = &["when", "with", "without"];

impl Cop for ContextWording {
    fn name(&self) -> &'static str {
        "RSpec/ContextWording"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"context", b"shared_context"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !is_context_call(source, node) {
            return;
        }
        let Some(desc) = first_string_arg(source, node) else {
            return;
        };
        let Some(text) = string_lit_text(source, desc) else {
            return;
        };
        let patterns = allowed_patterns(config);
        if patterns.iter().any(|re| re.is_match(text)) {
            return;
        }
        push_offense(self, source, desc, &patterns, diagnostics);
    }
}

fn is_context_call(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(
        bare_rspec_call(source, node),
        Some(b"context" | b"shared_context")
    )
}

fn first_string_arg<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    argument_nodes(node)
        .into_iter()
        .find(|a| string_lit_text(source, *a).is_some())
}

fn push_offense(
    cop: &ContextWording,
    source: &SourceFile,
    desc: Node<'_>,
    patterns: &[Regex],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(desc.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message(patterns));
    diag.highlight_length = desc.end_byte() - desc.start_byte();
    diagnostics.push(diag);
}

fn string_list(config: &CopConfig, key: &str) -> Vec<String> {
    match config.options.get(key) {
        Some(serde_yml::Value::Sequence(items)) => items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        Some(serde_yml::Value::String(s)) => vec![s.clone()],
        _ => Vec::new(),
    }
}

fn prefixes(config: &CopConfig) -> Vec<String> {
    let list = string_list(config, "Prefixes");
    if list.is_empty() && !config.options.contains_key("Prefixes") {
        return DEFAULT_PREFIXES.iter().map(|s| (*s).to_string()).collect();
    }
    list
}

fn allowed_patterns(config: &CopConfig) -> Vec<Regex> {
    let mut out: Vec<Regex> = string_list(config, "AllowedPatterns")
        .into_iter()
        .filter_map(|p| Regex::new(&p).ok())
        .collect();
    for pre in prefixes(config) {
        if let Ok(re) = Regex::new(&format!("^{}\\b", regex::escape(&pre))) {
            out.push(re);
        }
    }
    out
}

fn message(patterns: &[Regex]) -> String {
    if patterns.is_empty() {
        return "Current settings will always report an offense. Please add allowed words to `Prefixes` or `AllowedPatterns`.".into();
    }
    let mut parts: Vec<String> = patterns.iter().map(|re| format!("/{}/", re.as_str())).collect();
    if parts.len() == 1 {
        return format!("Context description should match {}.", parts[0]);
    }
    let last = parts.pop().unwrap();
    format!(
        "Context description should match {}, or {}.",
        parts.join(", "),
        last
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    crate::cop_fixture_tests!(ContextWording, "cops/rspec/context_wording");

    #[test]
    fn custom_prefixes_from_config() {
        let mut options = HashMap::new();
        options.insert(
            "Prefixes".into(),
            serde_yml::Value::Sequence(
                ["when", "if", "COMPLEX_TEST"]
                    .into_iter()
                    .map(|s| serde_yml::Value::String(s.into()))
                    .collect(),
            ),
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &ContextWording,
            b"context 'the display name not present' do
        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ RSpec/ContextWording: Context description should match /^when\\b/, /^if\\b/, or /^COMPLEX_TEST\\b/.
end
",
            CopConfig {
                options,
                ..CopConfig::default()
            },
        );
    }
}
