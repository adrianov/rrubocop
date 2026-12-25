//! Style/RedundantRegexpEscape — escapes that need no escape inside regexp literals.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_regexp_escape.rb
//!
//! Escapes inside character classes are never reported: the reference's parsed
//! regexp trees (rubocop-ast on the prism engine, ruby >= 4) yield no escapes
//! within sets, so reference full runs stay quiet on in-class escapes; we match
//! that observed semantic.

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantRegexpEscape;

const MSG: &str = "Redundant escape inside regexp literal.";

const ALLOWED_ALWAYS: &[u8] = b" \n[]^\\#";
const OUTSIDE_CLASS_METACHAR: &[u8] = b".*+?{}()|$";

/// Record the escape at `i`; returns the next scan index (None = stop).
fn escape_at(
    bytes: &[u8],
    content: std::ops::Range<usize>,
    i: usize,
    depth: usize,
    out: &mut Vec<Escape>,
) -> Option<usize> {
    let after = i + 1;
    if after >= content.end {
        return None;
    }
    let ch = bytes[after];
    if matches!(ch, b'u' | b'x') && bytes.get(after + 1) == Some(&b'{') {
        // Multi-byte brace escapes: \u{...} / \x{...}
        out.push(Escape {
            offset: i - content.start,
            ch,
            within_class: depth > 0,
        });
        return Some(skip_braces(bytes, after + 2, content.end));
    }
    out.push(Escape {
        offset: i - content.start,
        ch,
        within_class: depth > 0,
    });
    Some(i + 2)
}

/// Skip to just past the matching closing brace.
fn skip_braces(bytes: &[u8], from: usize, end: usize) -> usize {
    let mut j = from;
    let mut braces = 1;
    while j < end && braces > 0 {
        if bytes[j] == b'{' {
            braces += 1;
        } else if bytes[j] == b'}' {
            braces -= 1;
        }
        j += 1;
    }
    j
}

struct Escape {
    /// Content offset of the backslash.
    offset: usize,
    ch: u8,
    within_class: bool,
}

/// Bounded scan of regexp content: collects escapes, skipping interpolations
/// and tracking character-class depth.
fn escapes(bytes: &[u8], content: std::ops::Range<usize>) -> Vec<Escape> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut i = content.start;
    while i < content.end {
        let next = content_step(bytes, content.clone(), i, &mut depth, &mut out);
        let Some(next) = next else {
            break;
        };
        i = next;
    }
    out
}

/// Advance past one content unit, tracking class depth; None = stop.
fn content_step(
    bytes: &[u8],
    content: std::ops::Range<usize>,
    i: usize,
    depth: &mut usize,
    out: &mut Vec<Escape>,
) -> Option<usize> {
    match bytes[i] {
        b'\\' => escape_at(bytes, content, i, *depth, out),
        b'#' if interp_opens(bytes, i) => {
            // Interpolation: skip to the matching closing brace.
            Some(skip_braces(bytes, i + 2, content.end))
        }
        b'[' | b']' => bracket_step(bytes, i, depth),
        _ => Some(i + 1),
    }
}

fn interp_opens(bytes: &[u8], i: usize) -> bool {
    bytes.get(i + 1) == Some(&b'{')
}

/// `[` opens a class, `]` closes one; both are single-byte steps.
fn bracket_step(bytes: &[u8], i: usize, depth: &mut usize) -> Option<usize> {
    if bytes[i] == b'[' {
        *depth += 1;
    } else {
        *depth = depth.saturating_sub(1);
    }
    Some(i + 1)
}

/// Delimiter byte range of a `regex` node: (content_start, content_end, begin_last, end_first).
fn regex_parts<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(usize, usize, u8, u8)> {
    if node.kind() != "regex" {
        return None;
    }
    let (begin, end) = delim_tokens(node)?;
    let bytes = source.as_bytes();
    Some((
        begin.end_byte(),
        end.start_byte(),
        delim_byte(bytes, begin, false)?,
        delim_byte(bytes, end, true)?,
    ))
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

fn delim_byte(bytes: &[u8], node: Node<'_>, last: bool) -> Option<u8> {
    let text = &bytes[node.start_byte()..node.end_byte()];
    if last {
        text.first().copied()
    } else {
        text.last().copied()
    }
}

fn alnum(ch: u8) -> bool {
    // Multibyte characters count as alnum for the reference's `[[:alnum:]]` check.
    ch.is_ascii_alphanumeric() || ch >= 0x80
}

fn allowed(esc: &Escape, delims: (u8, u8)) -> bool {
    let ch = esc.ch;
    if alnum(ch) {
        return true;
    }
    if ALLOWED_ALWAYS.contains(&ch) || ch == delims.0 || ch == delims.1 {
        return true;
    }
    if esc.within_class {
        return true;
    }
    OUTSIDE_CLASS_METACHAR.contains(&ch)
}

fn detect(source: &SourceFile, node: Node<'_>) -> Vec<(usize, usize)> {
    let Some((content_start, content_end, d0, d1)) = regex_parts(source, node) else {
        return Vec::new();
    };
    let content = content_start..content_end;
    let bytes = source.as_bytes();
    escapes(bytes, content.clone())
        .into_iter()
        .filter(|esc| !allowed(esc, (d0, d1)))
        .map(|esc| (content_start + esc.offset, content_start + esc.offset + 2))
        .collect()
}

impl Cop for RedundantRegexpEscape {
    fn name(&self) -> &'static str {
        "Style/RedundantRegexpEscape"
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
        for (start, end) in detect(source, node) {
            let (line, col) = source.offset_to_line_col(start);
            let mut diag = self.diagnostic(source, line, col, MSG.to_string());
            diag.highlight_length = end - start;
            if push_replace(&mut corrections, start, end, "", self.name()) {
                diag.corrected = true;
            }
            diagnostics.push(diag);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantRegexpEscape, "cops/style/redundant_regexp_escape");
}
