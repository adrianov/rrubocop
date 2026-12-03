//! Style/PercentQLiterals — `%q` vs `%Q` when case swap keeps meaning.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct PercentQLiterals;

const LOWER_CASE_Q_MSG: &str = "Do not use `%Q` unless interpolation is needed. Use `%q`.";
const UPPER_CASE_Q_MSG: &str = "Use `%Q` instead of `%q`.";

impl Cop for PercentQLiterals {
    fn name(&self) -> &'static str {
        "Style/PercentQLiterals"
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
        let text = node_bytes(source, node);
        let Some((msg, from_upper)) =
            mismatch(config.get_str("EnforcedStyle", "lower_case_q"), text)
        else {
            return;
        };
        if !case_swap_safe(node, text) {
            return;
        }
        report(self, source, node, msg, from_upper, diagnostics, &mut corrections);
    }
}

fn report(
    cop: &PercentQLiterals,
    source: &SourceFile,
    node: Node<'_>,
    msg: &str,
    from_upper: bool,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg.to_string());
    let letter_at = node.start_byte() + 1;
    let repl = if from_upper { "q" } else { "Q" };
    if push_replace(corrections, letter_at, letter_at + 1, repl, cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn mismatch(style: &str, text: &[u8]) -> Option<(&'static str, bool)> {
    match style {
        "lower_case_q" if text.starts_with(b"%Q") => Some((LOWER_CASE_Q_MSG, true)),
        "upper_case_q" if text.starts_with(b"%q") => Some((UPPER_CASE_Q_MSG, false)),
        _ => None,
    }
}

fn case_swap_safe(node: Node<'_>, text: &[u8]) -> bool {
    if has_interpolation(node) {
        return false;
    }
    let body = text.get(3..text.len().saturating_sub(1)).unwrap_or(text);
    !body.contains(&b'\\') && !body.windows(2).any(|w| w == [b'#', b'{'])
}

fn has_interpolation(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .any(|c| c.kind() == "interpolation")
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(PercentQLiterals, "cops/style/percent_q_literals");
}
