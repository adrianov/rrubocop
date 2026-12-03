//! Style/BarePercentLiterals — `%()` vs `%Q()` per EnforcedStyle.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct BarePercentLiterals;

impl Cop for BarePercentLiterals {
    fn name(&self) -> &'static str {
        "Style/BarePercentLiterals"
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
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((good, bad, repl)) = style_fix(source, node, config) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(
            source,
            line,
            col,
            format!("Use `%{good}` instead of `%{bad}`."),
        );
        if push_replace(
            &mut corrections,
            node.start_byte(),
            begin_end(source, node),
            repl,
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

fn style_fix<'a>(
    source: &'a SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<(&'static str, &'static str, &'static str)> {
    let text = node_bytes(source, node);
    let style = config.get_str("EnforcedStyle", "bare_percent");
    if style == "percent_q" && is_bare_percent(text) {
        return Some(("Q", "", "%Q"));
    }
    if style == "bare_percent" && text.starts_with(b"%Q") {
        return Some(("", "Q", "%"));
    }
    None
}

fn is_bare_percent(text: &[u8]) -> bool {
    text.len() >= 2 && text[0] == b'%' && !text[1].is_ascii_alphanumeric()
}

fn begin_end(source: &SourceFile, node: Node<'_>) -> usize {
    let mut cur = node.walk();
    if let Some(open) = node.children(&mut cur).find(|c| !c.is_named()) {
        return open.end_byte();
    }
    let text = node_bytes(source, node);
    let n = if text.starts_with(b"%Q") || text.starts_with(b"%q") {
        2
    } else {
        1
    };
    node.start_byte() + n
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(BarePercentLiterals, "cops/style/bare_percent_literals");
}
