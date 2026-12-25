//! Style/RedundantRegexpCharacterClass — single-element `[x]` character classes.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_regexp_character_class.rb

mod class_scan;
mod elements;

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig, Diagnostic};
use crate::correction::Correction;
use crate::parse::source::SourceFile;

use class_scan::scan_class;
use elements::collect_hits;

pub struct RedundantRegexpCharacterClass;

fn msg(char_class: &str, element: &str) -> String {
    format!("Redundant single-element character class, `{char_class}` can be replaced with `{element}`.")
}

fn regex_delims<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(usize, usize, String)> {
    if node.kind() != "regex" {
        return None;
    }
    let (begin, end) = delim_tokens(node)?;
    let bytes = source.as_bytes();
    let delim = String::from_utf8_lossy(&bytes[end.start_byte()..end.end_byte()]).into_owned();
    Some((begin.end_byte(), end.start_byte(), delim))
}

/// The regex's anonymous delimiter tokens: first and last unnamed children.
fn delim_tokens(node: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    let mut begin = None;
    let mut end = None;
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if !child.is_named() {
            if begin.is_none() {
                begin = Some(child);
            }
            end = Some(child);
        }
    }
    Some((begin?, end?))
}

/// True for `/re/x` (flag suffix) or inline `(?x)`.
fn extended(source: &SourceFile, node: Node<'_>, end_delim: &str) -> bool {
    if end_delim.contains('x') {
        return true;
    }
    has_inline_x(node_bytes(source, node))
}

fn has_inline_x(bytes: &[u8]) -> bool {
    bytes.windows(3).any(|w| w == b"(?x")
}

type Hit = (usize, usize, String, String);

fn detect(source: &SourceFile, node: Node<'_>) -> Vec<Hit> {
    let Some((content_start, content_end, end_delim)) = regex_delims(source, node) else {
        return Vec::new();
    };
    let content = content_start..content_end;
    let bytes = source.as_bytes();
    let x_mode = extended(source, node, &end_delim) || has_inline_x(&bytes[content.clone()]);
    let mut out = Vec::new();
    let mut i = content.start;
    while i < content.end {
        match top_level_step(bytes, content.clone(), i, x_mode, &mut out) {
            Some(next) => i = next,
            None => break,
        }
    }
    out
}

/// Advance past one top-level unit, recording class hits. Returns the next
/// index, or None to stop the scan.
fn top_level_step(
    bytes: &[u8],
    content: std::ops::Range<usize>,
    i: usize,
    x_mode: bool,
    out: &mut Vec<Hit>,
) -> Option<usize> {
    match *bytes.get(i)? {
        b'\\' => escape_advance(bytes, content, i),
        b'#' if bytes.get(i + 1) == Some(&b'{') => Some(skip_interpolation(bytes, i, content.end)),
        b'[' => class_advance(bytes, content, i, x_mode, out),
        _ => Some(i + 1),
    }
}

/// Escapes at top level (including `\[` and `\u{…}`).
fn escape_advance(bytes: &[u8], content: std::ops::Range<usize>, i: usize) -> Option<usize> {
    let after = i + 1;
    if after >= content.end {
        return None;
    }
    let ch = *bytes.get(after)?;
    if matches!(ch, b'u' | b'x') && bytes.get(after + 1) == Some(&b'{') {
        Some(brace_escape_end(bytes, content, after))
    } else {
        Some(i + 2)
    }
}

fn class_advance(
    bytes: &[u8],
    content: std::ops::Range<usize>,
    i: usize,
    x_mode: bool,
    out: &mut Vec<Hit>,
) -> Option<usize> {
    match scan_class(bytes, content.clone(), i - content.start) {
        Some((class, next)) => {
            collect_hits(bytes, content.clone(), &class, x_mode, out);
            Some(content.start + next)
        }
        None => Some(i + 1),
    }
}

fn skip_interpolation(bytes: &[u8], start: usize, end: usize) -> usize {
    let mut j = start + 2;
    let mut braces = 1;
    while j < end && braces > 0 {
        match bytes[j] {
            b'{' => braces += 1,
            b'}' => braces -= 1,
            _ => {}
        }
        j += 1;
    }
    j
}

/// End offset of a `\u{…}`/`\x{…}` brace escape at top level.
fn brace_escape_end(bytes: &[u8], content: std::ops::Range<usize>, after: usize) -> usize {
    let mut j = after + 2;
    let mut braces = 1;
    while j < content.end && braces > 0 {
        match bytes[j] {
            b'{' => braces += 1,
            b'}' => braces -= 1,
            _ => {}
        }
        j += 1;
    }
    j
}

impl Cop for RedundantRegexpCharacterClass {
    fn name(&self) -> &'static str {
        "Style/RedundantRegexpCharacterClass"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["regex"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        for (start, end, class_text, element) in detect(source, node) {
            let (line, col) = source.offset_to_line_col(start);
            let mut diag = self.diagnostic(source, line, col, msg(&class_text, &element));
            diag.highlight_length = end - start;
            if push_replace(&mut corrections, start, end, element, self.name()) {
                diag.corrected = true;
            }
            diagnostics.push(diag);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RedundantRegexpCharacterClass,
        "cops/style/redundant_regexp_character_class"
    );
}
