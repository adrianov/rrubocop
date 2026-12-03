//! Style/RedundantPercentQ — `%q`/`%Q` when `'`/`"` would do.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::style::heuristics::double_quotes_required;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantPercentQ;

impl Cop for RedundantPercentQ {
    fn name(&self) -> &'static str {
        "Style/RedundantPercentQ"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["string"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let bytes = node_bytes(source, node);
        let Some(kind) = redundant_kind(node, bytes) else {
            return;
        };
        report(self, source, node, kind, bytes, diagnostics, &mut corrections);
    }
}

enum PercentQKind {
    Lower,
    Upper,
}

fn redundant_kind(node: Node<'_>, bytes: &[u8]) -> Option<PercentQKind> {
    let kind = percent_q_kind(bytes)?;
    if bytes.contains(&b'\'') && bytes.contains(&b'"') {
        return None;
    }
    let ok = match kind {
        PercentQKind::Lower => !acceptable_q(bytes),
        PercentQKind::Upper => !acceptable_capital_q(node, bytes),
    };
    ok.then_some(kind)
}

fn percent_q_kind(b: &[u8]) -> Option<PercentQKind> {
    if b.starts_with(b"%Q") {
        Some(PercentQKind::Upper)
    } else if b.starts_with(b"%q") {
        Some(PercentQKind::Lower)
    } else {
        None
    }
}

fn has_interpolation_text(src: &[u8]) -> bool {
    let s = std::str::from_utf8(src).unwrap_or("");
    s.contains("#{") && s.contains('}')
}

fn escaped_non_backslash(src: &[u8]) -> bool {
    let mut i = 0;
    while i + 1 < src.len() {
        if src[i] == b'\\' {
            if src[i + 1] != b'\\' {
                return true;
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    false
}

fn acceptable_q(src: &[u8]) -> bool {
    (has_interpolation_text(src) && src.contains(&b'\'')) || escaped_non_backslash(src)
}

fn acceptable_capital_q(node: Node<'_>, src: &[u8]) -> bool {
    if !src.contains(&b'"') {
        return false;
    }
    if has_interpolation_text(src) {
        return true;
    }
    !node
        .named_children(&mut node.walk())
        .any(|ch| ch.kind() == "interpolation")
        && double_quotes_required(src)
}

fn message(kind: PercentQKind) -> String {
    match kind {
        PercentQKind::Lower => {
            "Use `%q` only for strings that contain both single quotes and double quotes."
                .to_string()
        }
        PercentQKind::Upper => {
            "Use `%Q` only for strings that contain both single quotes and double quotes, or for dynamic strings that contain double quotes."
                .to_string()
        }
    }
}

fn report(
    cop: &RedundantPercentQ,
    source: &SourceFile,
    node: Node<'_>,
    kind: PercentQKind,
    bytes: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message(kind));
    diag.highlight_length = node.end_byte() - node.start_byte();
    diag.corrected = autocorrect(node, bytes, corrections, cop.name());
    diagnostics.push(diag);
}

fn autocorrect(
    node: Node<'_>,
    bytes: &[u8],
    corrections: &mut Option<&mut Vec<Correction>>,
    cop_name: &'static str,
) -> bool {
    let Some((open, close)) = delimiters(node) else {
        return false;
    };
    let q = quote_for(bytes).to_string();
    push_replace(
        corrections,
        open.start_byte(),
        open.end_byte(),
        q.clone(),
        cop_name,
    ) && push_replace(
        corrections,
        close.start_byte(),
        close.end_byte(),
        q,
        cop_name,
    )
}

fn delimiters(node: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    let children: Vec<_> = node.children(&mut node.walk()).collect();
    let open = *children.first()?;
    let close = *children.last()?;
    (open.id() != close.id()).then_some((open, close))
}

fn quote_for(bytes: &[u8]) -> char {
    let s = std::str::from_utf8(bytes).unwrap_or("");
    if (s.starts_with("%Q") && !s[2..].contains('"')) || s.contains('\'') {
        '"'
    } else {
        '\''
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantPercentQ, "cops/style/redundant_percent_q");
}
