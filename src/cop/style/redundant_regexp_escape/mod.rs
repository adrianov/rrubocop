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
mod scan;

use crate::parse::source::SourceFile;

use scan::{escapes, Escape};

pub struct RedundantRegexpEscape;

const MSG: &str = "Redundant escape inside regexp literal.";

const ALLOWED_ALWAYS: &[u8] = b" \n[]^\\#";
const OUTSIDE_CLASS_METACHAR: &[u8] = b".*+?{}()|$";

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

fn detect(
    source: &SourceFile,
    node: Node<'_>,
) -> Vec<(usize, usize)> {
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
