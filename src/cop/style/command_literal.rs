//! Style/CommandLiteral — backticks vs `%x` for command literals.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct CommandLiteral;

const MSG_USE_BACKTICKS: &str = "Use backticks around command string.";
const MSG_USE_PERCENT_X: &str = "Use `%x` around command string.";

impl Cop for CommandLiteral {
    fn name(&self) -> &'static str {
        "Style/CommandLiteral"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["subshell"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if is_heredoc_cmd(source, node) {
            return;
        }
        let backtick = is_backtick(source, node);
        let disallowed_bt =
            !config.get_bool("AllowInnerBackticks", false) && body_has_backtick(source, node);
        let Some(msg) = offense_msg(
            config.get_str("EnforcedStyle", "backticks"),
            backtick,
            disallowed_bt,
            is_multiline(node),
        ) else {
            return;
        };
        report(self, source, node, msg, backtick, diagnostics, &mut corrections);
    }
}

fn offense_msg(
    style: &str,
    backtick: bool,
    disallowed_bt: bool,
    multiline: bool,
) -> Option<&'static str> {
    if backtick {
        match style {
            "backticks" if disallowed_bt => Some(MSG_USE_PERCENT_X),
            "percent_x" => Some(MSG_USE_PERCENT_X),
            "mixed" if multiline || disallowed_bt => Some(MSG_USE_PERCENT_X),
            _ => None,
        }
    } else {
        match style {
            "backticks" if !disallowed_bt => Some(MSG_USE_BACKTICKS),
            "mixed" if !multiline && !disallowed_bt => Some(MSG_USE_BACKTICKS),
            _ => None,
        }
    }
}

fn report(
    cop: &CommandLiteral,
    source: &SourceFile,
    node: Node<'_>,
    msg: &str,
    backtick: bool,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg.to_string());
    if apply_delim_fix(cop, source, node, backtick, corrections) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn apply_delim_fix(
    cop: &CommandLiteral,
    source: &SourceFile,
    node: Node<'_>,
    backtick: bool,
    corrections: &mut Option<&mut Vec<Correction>>,
) -> bool {
    if body_has_backtick(source, node) {
        return false;
    }
    let Some((open, close)) = delimiter_pair(node) else {
        return false;
    };
    let (new_open, new_close) = if backtick {
        ("%x(", ")")
    } else {
        ("`", "`")
    };
    push_replace(corrections, open.start_byte(), open.end_byte(), new_open, cop.name())
        | push_replace(
            corrections,
            close.start_byte(),
            close.end_byte(),
            new_close,
            cop.name(),
        )
}

fn is_backtick(source: &SourceFile, node: Node<'_>) -> bool {
    node_bytes(source, node).starts_with(b"`")
}

fn is_multiline(node: Node<'_>) -> bool {
    node.start_position().row != node.end_position().row
}

fn body_has_backtick(source: &SourceFile, node: Node<'_>) -> bool {
    let Some((open, close)) = delimiter_pair(node) else {
        return false;
    };
    source.as_bytes()[open.end_byte()..close.start_byte()].contains(&b'`')
}

fn delimiter_pair(node: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    let mut cur = node.walk();
    let kids: Vec<_> = node.children(&mut cur).filter(|c| !c.is_named()).collect();
    (kids.len() >= 2).then(|| (kids[0], kids[kids.len() - 1]))
}

fn is_heredoc_cmd(source: &SourceFile, node: Node<'_>) -> bool {
    node_bytes(source, node).starts_with(b"<<")
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(CommandLiteral, "cops/style/command_literal");
}
