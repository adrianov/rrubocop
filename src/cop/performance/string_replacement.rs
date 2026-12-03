//! Performance/StringReplacement — `tr` / `delete` instead of single-character `gsub`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, is_const_named};
use crate::cop::shared::{method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::regex_meta as meta;
use super::util::{Hit, emit_opt, plain_string};

pub struct StringReplacement;

fn regex_text(body: &str) -> Option<String> {
    meta::deterministic_regex(body).then(|| meta::interpret_string_escapes(body))
}

/// The one character a `gsub` pattern matches (`None` when it is anything else).
fn pattern_char(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let text = match node.kind() {
        "string" => plain_string(source, node)?,
        "regex" => regex_text(&meta::literal_regex_body(source, node)?)?,
        "call" => regex_text(&regexp_new_source(source, node)?)?,
        _ => return None,
    };
    (text.chars().count() == 1).then_some(text)
}

/// Source of `Regexp.new(/re/)`, `Regexp.compile("re")` (plain, flag-free).
fn regexp_new_source(source: &SourceFile, node: Node<'_>) -> Option<String> {
    call_receiver(node).filter(|r| r.kind() == "constant" && is_const_named(source, *r, b"Regexp"))?;
    if !matches!(call_method_name(source, node)?, b"new" | b"compile") {
        return None;
    }
    let [arg] = argument_nodes(node)[..] else {
        return None;
    };
    match arg.kind() {
        "regex" => meta::literal_regex_body(source, arg),
        _ => plain_string(source, arg),
    }
}

fn operands<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, String, String)> {
    let [first, second] = argument_nodes(node)[..] else {
        return None;
    };
    let replacement = plain_string(source, second).filter(|s| s.chars().count() <= 1)?;
    Some((first, pattern_char(source, first)?, replacement))
}

fn closing(source: &SourceFile, node: Node<'_>) -> &'static str {
    match node.child_by_field_name("arguments") {
        Some(args) if node_bytes(source, args).first() == Some(&b'(') => ")",
        _ => "",
    }
}

/// Edits for the pattern argument (to a string literal) and the dropped replacement.
fn rewrite_args(source: &SourceFile, node: Node<'_>, first: Node<'_>, ch: &str, with: &str, hit: Hit) -> Hit {
    let hit = if first.kind() == "string" {
        hit
    } else {
        hit.edit(first.start_byte(), first.end_byte(), meta::to_string_literal(ch))
    };
    if with.is_empty() { hit.edit(first.end_byte(), node.end_byte(), closing(source, node)) } else { hit }
}

fn message(method: &[u8], prefer: &str) -> String {
    format!("Use `{prefer}` instead of `{}`.", String::from_utf8_lossy(method))
}

fn prefer_name(method: &[u8], with: &str) -> String {
    let bang = if method.ends_with(b"!") { "!" } else { "" };
    format!("{}{bang}", if with.is_empty() { "delete" } else { "tr" })
}

fn selector_hit(source: &SourceFile, node: Node<'_>, with: &str) -> Option<Hit> {
    let (sel, method) = (method_node(node)?, call_method_name(source, node)?);
    let prefer = prefer_name(method, with);
    let (start, end) = (sel.start_byte(), sel.end_byte());
    Some(Hit::new(start, node.end_byte(), message(method, &prefer)).edit(start, end, prefer))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let (first, ch, with) = operands(source, node)?;
    Some(rewrite_args(source, node, first, &ch, &with, selector_hit(source, node, &with)?))
}

impl Cop for StringReplacement {
    fn name(&self) -> &'static str {
        "Performance/StringReplacement"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"gsub", b"gsub!"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(self, source, offense(source, node), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(StringReplacement, "cops/performance/string_replacement");
}
