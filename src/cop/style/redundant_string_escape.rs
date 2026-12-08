//! Style/RedundantStringEscape — drop needless escapes in strings.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantStringEscape;

const MSG: &str = "Redundant escape of %<char>s inside string literal.";

impl Cop for RedundantStringEscape {
    fn name(&self) -> &'static str {
        "Style/RedundantStringEscape"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["escape_sequence"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(ch) = redundant_char(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            MSG.replace("%<char>s", &ch.to_string()),
        ));
    }
}

fn redundant_char(source: &SourceFile, node: Node<'_>) -> Option<char> {
    let bytes = node_bytes(source, node);
    if bytes.len() < 2 || bytes[0] != b'\\' {
        return None;
    }
    // Regex / symbol escapes are not string literals.
    string_root(node)?;
    let escaped = bytes[1] as char;
    if allowed_escape(source, node, bytes) {
        return None;
    }
    Some(escaped)
}

fn allowed_escape(source: &SourceFile, node: Node<'_>, bytes: &[u8]) -> bool {
    let escaped = bytes.get(1).copied().unwrap_or(0);
    if interpolation_disabled(source, node) {
        return true;
    }
    if escaped == b'\n'
        || escaped == b'\\'
        || escaped.is_ascii_alphanumeric()
    {
        return true;
    }
    if disabling_interpolation(source, node, bytes) {
        return true;
    }
    delimiter(source, node, escaped)
}

fn string_root(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node;
    while let Some(p) = cur.parent() {
        if matches!(
            p.kind(),
            "string" | "heredoc_body" | "%W" | "%w" | "%Q" | "%q"
        ) || p.kind().contains("string")
            || p.kind().contains("heredoc")
        {
            return Some(p);
        }
        if matches!(p.kind(), "program" | "method" | "class" | "module") {
            break;
        }
        cur = p;
    }
    None
}

fn interpolation_disabled(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(root) = string_root(node) else {
        return false;
    };
    let text = node_bytes(source, root);
    text.starts_with(b"'")
        || text.starts_with(b"%q")
        || text.starts_with(b"%w")
        || (root.kind().contains("heredoc") && text.windows(2).any(|w| w == b"<<'"))
}

fn delimiter(source: &SourceFile, node: Node<'_>, escaped: u8) -> bool {
    let Some(root) = string_root(node) else {
        return false;
    };
    if root.kind().contains("heredoc") {
        return false;
    }
    let text = node_bytes(source, root);
    percent_delim(text, escaped)
        || text.first() == Some(&escaped)
        || text.last() == Some(&escaped)
}

fn percent_delim(text: &[u8], escaped: u8) -> bool {
    if !(text.starts_with(b"%") && text.len() >= 3) {
        return false;
    }
    let delim = text[2];
    escaped == delim || escaped == closing_delim(delim)
}

fn closing_delim(open: u8) -> u8 {
    match open {
        b'(' => b')',
        b'[' => b']',
        b'{' => b'}',
        b'<' => b'>',
        c => c,
    }
}

fn disabling_interpolation(source: &SourceFile, node: Node<'_>, bytes: &[u8]) -> bool {
    // Allow \#{...}, \#$foo, \#@foo, \#@@foo
    if bytes == b"\\#" {
        let after = source.as_bytes().get(node.end_byte()).copied();
        return matches!(after, Some(b'{') | Some(b'$') | Some(b'@'));
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantStringEscape, "cops/style/redundant_string_escape");
}
