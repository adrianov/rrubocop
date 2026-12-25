//! Offense anchors/messages for `Lint/SafeNavigationConsistency`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_safe_navigation, node_bytes, push_replace};
use crate::cop::Cop;
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::SafeNavigationConsistency;

const USE_DOT_MSG: &str = "Use `.` instead of unnecessary `&.`.";
const USE_SAFE_NAVIGATION_MSG: &str = "Use `&.` for consistency with safe navigation.";

pub(super) fn already_appropriate(source: &SourceFile, operand: Node<'_>, dot_op: &str) -> bool {
    if call_safe_navigation(operand) && dot_op == "&." {
        return true;
    }
    if dot_op != "." {
        return false;
    }
    !call_safe_navigation(operand) || is_operator_method(source, operand)
}

fn is_operator_method(source: &SourceFile, operand: Node<'_>) -> bool {
    call_method_name(source, operand)
        .map(|name| name.iter().any(|b| !is_plain_name_byte(*b)))
        .unwrap_or(false)
}

fn is_plain_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'?' || b == b'!' || b == b'='
}

pub(super) fn register_offense(
    cop: &SafeNavigationConsistency,
    source: &SourceFile,
    operand: Node<'_>,
    dot_op: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let message = offense_message(dot_op);
    let Some((start, dot)) = offense_anchor(source, operand) else {
        return;
    };
    let (line, col) = source.offset_to_line_col(start);
    diagnostics.push(cop.diagnostic(source, line, col, message.to_string()));
    if let Some(dot) = dot {
        push_replace(corrections, dot.start_byte(), dot.end_byte(), dot_op, cop.name());
    }
}

fn offense_message(dot_op: &str) -> &'static str {
    if dot_op == "." {
        USE_DOT_MSG
    } else {
        USE_SAFE_NAVIGATION_MSG
    }
}

/// Anchor position plus the dot token (when the correction replaces a dot).
fn offense_anchor<'a>(
    source: &SourceFile,
    operand: Node<'a>,
) -> Option<(usize, Option<Node<'a>>)> {
    if is_operator_method(source, operand) {
        return Some((operand.start_byte(), None));
    }
    let dot = dot_token(source, operand)?;
    Some((dot.start_byte(), Some(dot)))
}

fn dot_token<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    node.children(&mut node.walk())
        .find(|c| !c.is_named() && matches!(node_bytes(source, *c), b"." | b"&."))
}
