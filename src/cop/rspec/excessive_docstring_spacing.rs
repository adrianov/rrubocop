//! RSpec/ExcessiveDocstringSpacing — trim extra spaces in example/group strings.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, is_example, is_group, string_lit_text,
};
use crate::cop::shared::{argument_nodes, node_bytes, node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ExcessiveDocstringSpacing;

const MSG: &str = "Excessive whitespace.";

fn description_arg<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, String)> {
    let arg = argument_nodes(node)
        .into_iter()
        .find(|a| matches!(a.kind(), "string" | "raw_string" | "string_content"))?;
    let text = doc_text(source, arg)?;
    excessive_whitespace(&text).then_some((arg, text))
}

fn doc_text(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if let Some(t) = string_lit_text(source, node) {
        return Some(t.to_string());
    }
    if node.kind() == "string" {
        let mut cur = node.walk();
        let parts: Vec<String> = node
            .named_children(&mut cur)
            .filter_map(|c| string_part(source, c))
            .collect();
        return (!parts.is_empty()).then(|| parts.join(""));
    }
    None
}

fn string_part(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "string_content" => Some(node_text(source, node)),
        "string" | "raw_string" => string_lit_text(source, node).map(str::to_string),
        _ => None,
    }
}

fn excessive_whitespace(text: &str) -> bool {
    text.chars().next().is_some_and(char::is_whitespace)
        || text.chars().last().is_some_and(char::is_whitespace)
        || text.contains("  ")
}

fn strip_excessive(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn quote_pair(full: &str) -> Option<(&'static str, &'static str)> {
    if full.starts_with('"') {
        Some(("\"", "\""))
    } else if full.starts_with('\'') {
        Some(("'", "'"))
    } else {
        None
    }
}

fn quoted_inner<'a>(source: &'a SourceFile, arg: Node<'a>) -> Option<&'a str> {
    let bytes = node_bytes(source, arg);
    let (prefix, suffix) = quote_pair(&node_text(source, arg))?;
    std::str::from_utf8(&bytes[prefix.len()..bytes.len().saturating_sub(suffix.len())]).ok()
}

fn inner_range(source: &SourceFile, arg: Node<'_>) -> Option<(usize, usize, String)> {
    let (prefix, suffix) = quote_pair(&node_text(source, arg))?;
    let raw = quoted_inner(source, arg)?;
    Some((
        arg.start_byte() + prefix.len(),
        arg.end_byte().saturating_sub(suffix.len()),
        strip_excessive(raw),
    ))
}

fn spacing_offense<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let name = bare_rspec_call(source, node)?;
    if !(is_example(name) || is_group(name)) {
        return None;
    }
    description_arg(source, node).map(|(arg, _)| arg)
}

impl Cop for ExcessiveDocstringSpacing {
    fn name(&self) -> &'static str {
        "RSpec/ExcessiveDocstringSpacing"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(arg) = spacing_offense(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(arg.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        if let Some((start, end, repl)) = inner_range(source, arg) {
            if push_replace(&mut corrections, start, end, repl, self.name()) {
                diag.corrected = true;
            }
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        ExcessiveDocstringSpacing,
        "cops/rspec/excessive_docstring_spacing"
    );
}
