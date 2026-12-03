//! RSpec/ExampleWording — avoid should/will/it prefixes and insufficient docs.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call};
use crate::cop::shared::{argument_nodes, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ExampleWording;

const MSG_SHOULD: &str = "Do not use should when describing your tests.";
const MSG_WILL: &str = "Do not use the future tense when describing your tests.";
const MSG_IT: &str = "Do not repeat 'it' when describing your tests.";
const MSG_INSUFFICIENT: &str = "Your example description is insufficient.";

fn description_node<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if !bare_rspec_call(source, node).is_some_and(|n| n == b"it") {
        return None;
    }
    argument_nodes(node)
        .into_iter()
        .find(|a| a.kind().contains("string"))
}

fn unquoted(source: &SourceFile, node: Node<'_>) -> String {
    let raw = node_text(source, node);
    raw.strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .or_else(|| raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')))
        .unwrap_or(raw.as_str())
        .to_string()
}

fn preprocess(message: &str) -> String {
    message.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

fn starts_should(msg: &str) -> bool {
    let lower = msg.to_ascii_lowercase();
    lower.starts_with("should ")
        || lower.starts_with("shouldn't ")
        || lower.starts_with("shouldn’t ")
        || lower == "should"
        || lower == "shouldn't"
        || lower == "shouldn’t"
}

fn starts_will(msg: &str) -> bool {
    let lower = msg.to_ascii_lowercase();
    lower.starts_with("will ")
        || lower.starts_with("won't ")
        || lower.starts_with("won’t ")
        || lower == "will"
        || lower == "won't"
        || lower == "won’t"
}

fn starts_it(msg: &str) -> bool {
    msg.to_ascii_lowercase().starts_with("it ")
}

fn prefix_offense(text: &str) -> Option<&'static str> {
    if starts_should(text) {
        Some(MSG_SHOULD)
    } else if starts_will(text) {
        Some(MSG_WILL)
    } else if starts_it(text) {
        Some(MSG_IT)
    } else {
        None
    }
}

fn disallowed_examples(config: &CopConfig) -> Vec<String> {
    config
        .options
        .get("DisallowedExamples")
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|i| i.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_else(|| vec!["works".into()])
}

fn insufficient_offense(text: &str, config: &CopConfig) -> Option<&'static str> {
    let pre = preprocess(text);
    disallowed_examples(config)
        .iter()
        .any(|d| preprocess(d) == pre)
        .then_some(MSG_INSUFFICIENT)
}

fn offense_message(source: &SourceFile, desc: Node<'_>, config: &CopConfig) -> Option<&'static str> {
    let text = unquoted(source, desc);
    prefix_offense(&text).or_else(|| insufficient_offense(&text, config))
}

fn docstring_span(source: &SourceFile, node: Node<'_>) -> (usize, usize) {
    let bytes = node_bytes(source, node);
    let start = node.start_byte();
    let end = node.end_byte();
    if bytes.len() >= 2 && (bytes[0] == b'\'' || bytes[0] == b'"') {
        return (start + 1, end.saturating_sub(1).max(start + 1));
    }
    (start, end)
}

impl Cop for ExampleWording {
    fn name(&self) -> &'static str {
        "RSpec/ExampleWording"
    }
    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }
    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }
    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"it"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(desc) = description_node(source, node) else {
            return;
        };
        let Some(msg) = offense_message(source, desc, config) else {
            return;
        };
        let (start, end) = docstring_span(source, desc);
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, msg.into());
        diag.highlight_length = end.saturating_sub(start).max(1);
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ExampleWording, "cops/rspec/example_wording");
}
