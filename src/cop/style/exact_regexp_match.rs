//! Style/ExactRegexpMatch — `\A...\z` regex → string equality.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, node_bytes, node_text, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ExactRegexpMatch;

const METHODS: &[&[u8]] = &[b"=~", b"===", b"!~", b"match", b"match?"];

fn slash_body(bytes: &[u8]) -> Option<&[u8]> {
    if !bytes.starts_with(b"/") || bytes.len() < 2 { return None; }
    let mut end = bytes.len() - 1;
    while end > 1 && bytes[end] != b'/' { end -= 1; }
    (end > 1).then(|| &bytes[1..end])
}

fn slash_flags(bytes: &[u8]) -> &[u8] {
    slash_body(bytes).map_or(b"", |body| &bytes[body.len() + 2..])
}

fn regex_interpolation(regex: Node<'_>) -> bool {
    let mut cur = regex.walk();
    regex.named_children(&mut cur).any(|c| c.kind() == "interpolation")
}

fn unescape_regex_literal(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            let next = bytes[i + 1];
            out.push(match next {
                b'n' => '\n', b't' => '\t', b'r' => '\r', b'\\' => '\\', b'\'' => '\'',
                _ => next as char,
            });
            i += 2;
        } else { out.push(bytes[i] as char); i += 1; }
    }
    out
}

fn has_regex_meta(mid: &[u8]) -> bool {
    let mut i = 0;
    while i < mid.len() {
        match mid[i] {
            b'\\' if i + 1 < mid.len() => i += 2,
            b'.' | b'*' | b'+' | b'?' | b'[' | b']' | b'(' | b')' | b'{' | b'}' | b'|'
            | b'^' | b'$' | b'#' => return true,
            _ => i += 1,
        }
    }
    false
}

fn exact_literal(body: &[u8]) -> Option<String> {
    if !body.starts_with(b"\\A") || !body.ends_with(b"\\z") || body.len() < 5 {
        return None;
    }
    let mid = &body[2..body.len() - 2];
    if has_regex_meta(mid) {
        return None;
    }
    Some(unescape_regex_literal(mid))
}

fn ruby_single_quoted(s: &str) -> String {
    let mut out = String::from("'");
    for c in s.chars() {
        if c == '\'' { out.push_str("\\'"); }
        else if c == '\\' { out.push_str("\\\\"); }
        else { out.push(c); }
    }
    out.push('\''); out
}

struct MatchCtx<'a> { recv: Node<'a>, method: &'a [u8] }

fn from_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(MatchCtx<'a>, Node<'a>)> {
    let method = call_method_name(source, node)?;
    if !METHODS.contains(&method) { return None; }
    let recv = call_receiver(node)?;
    let regex = argument_nodes(node).first().copied()?;
    Some((MatchCtx { recv, method }, regex))
}

fn regex_side<'a>(left: Node<'a>, right: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if right.kind() == "regex" {
        Some((left, right))
    } else if left.kind() == "regex" {
        Some((right, left))
    } else {
        None
    }
}

fn match_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let mut cur = node.walk();
    let op = node
        .children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))?;
    matches!(op, b"=~" | b"===" | b"!~").then_some(op)
}

fn from_binary<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(MatchCtx<'a>, Node<'a>)> {
    let op = match_op(source, node)?;
    let (recv, regex) = regex_side(
        node.child_by_field_name("left")?,
        node.child_by_field_name("right")?,
    )?;
    Some((MatchCtx { recv, method: op }, regex))
}

fn prefer_eq(source: &SourceFile, ctx: &MatchCtx<'_>, regex: Node<'_>) -> Option<String> {
    if regex.kind() != "regex" || regex_interpolation(regex) {
        return None;
    }
    let raw = node_bytes(source, regex);
    if !slash_flags(raw).is_empty() {
        return None;
    }
    let text = exact_literal(slash_body(raw)?)?;
    let cmp = if ctx.method == b"!~" { "!=" } else { "==" };
    Some(format!(
        "{} {cmp} {}",
        node_text(source, ctx.recv),
        ruby_single_quoted(&text)
    ))
}

fn detect(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let (ctx, regex) = from_call(source, node).or_else(|| from_binary(source, node))?;
    prefer_eq(source, &ctx, regex)
}

impl Cop for ExactRegexpMatch {
    fn name(&self) -> &'static str { "Style/ExactRegexpMatch" }
    fn supports_autocorrect(&self) -> bool { true }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "binary"] }
    fn check_node(&self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>) {
        let Some(prefer) = detect(source, node) else { return; };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, format!("Use `{prefer}`."));
        if push_replace(&mut corrections, node.start_byte(), node.end_byte(), prefer, self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests { use super::*; crate::cop_fixture_tests!(ExactRegexpMatch, "cops/style/exact_regexp_match"); }
