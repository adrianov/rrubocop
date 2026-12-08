//! Style/Next — `next` to skip iteration.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, node_line};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct Next;

const MSG: &str = "Use `next` to skip iteration.";
const ENUMERATORS: &[&str] = &[
    "each", "map", "select", "times", "upto", "downto", "reduce", "inject",
];

fn is_ternary(node: Node<'_>) -> bool {
    node.kind() == "conditional"
        || node
            .children(&mut node.walk())
            .any(|c| !c.is_named() && (c.kind() == "?" || c.kind() == ":"))
}

fn has_else(node: Node<'_>) -> bool {
    node.child_by_field_name("alternative").is_some()
}

fn call_iterating(source: &SourceFile, call: Node<'_>) -> bool {
    let Some(m) = call_method_name(source, call) else {
        return false;
    };
    std::str::from_utf8(m)
        .ok()
        .is_some_and(|s| ENUMERATORS.contains(&s))
}

fn unwrap_body(body: Node<'_>) -> Node<'_> {
    match body.kind() {
        "begin" | "body_statement" | "block_body" => {
            let mut cur = body.walk();
            body.named_children(&mut cur)
                .last()
                .map(unwrap_body)
                .unwrap_or(body)
        }
        "then" | "else" => {
            let mut cur = body.walk();
            body.named_children(&mut cur)
                .find(|c| !matches!(c.kind(), "then" | "else"))
                .map(unwrap_body)
                .unwrap_or(body)
        }
        _ => body,
    }
}

fn body_last_stmt(body: Node<'_>) -> Option<Node<'_>> {
    Some(unwrap_body(body))
}

fn branch_expr(node: Node<'_>) -> Option<Node<'_>> {
    let branch = node
        .child_by_field_name("consequence")
        .or_else(|| node.child_by_field_name("body"))
        .or_else(|| {
            // tree-sitter `unless` / `if` often use a `then` child without fields.
            let mut cur = node.walk();
            node.named_children(&mut cur)
                .find(|c| matches!(c.kind(), "then" | "else"))
        })?;
    Some(unwrap_body(branch))
}

fn exit_branch(node: Node<'_>) -> bool {
    branch_expr(node).is_some_and(|stmt| matches!(stmt.kind(), "break" | "return"))
}

/// RuboCop MinBodyLength: `(end.line - keyword.line) > MinBodyLength`.
fn min_len_ok(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    let need = config.get_f64("MinBodyLength", 1.0).round() as isize;
    let start = node_line(source, node) as isize;
    let end = source.offset_to_line_col(node.end_byte().saturating_sub(1)).0 as isize;
    end - start > need
}

fn modifier_allowed(node: Node<'_>, config: &CopConfig) -> bool {
    let modifier = matches!(node.kind(), "if_modifier" | "unless_modifier");
    !modifier || config.get_str("EnforcedStyle", "skip_modifier_ifs") != "skip_modifier_ifs"
}

fn trailing_if(body: Node<'_>) -> Option<Node<'_>> {
    let stmt = body_last_stmt(body)?;
    if matches!(
        stmt.kind(),
        "if" | "unless" | "if_modifier" | "unless_modifier"
    ) && !is_ternary(stmt)
        && !has_else(stmt)
        && !exit_branch(stmt)
    {
        Some(stmt)
    } else {
        None
    }
}

fn offense_node<'a>(
    iter: Node<'a>,
    source: &SourceFile,
    config: &CopConfig,
) -> Option<Node<'a>> {
    let body = iter.child_by_field_name("body")?;
    let if_node = trailing_if(body)?;
    if !modifier_allowed(if_node, config) || !min_len_ok(source, if_node, config) {
        return None;
    }
    Some(if_node)
}

impl Cop for Next {
    fn name(&self) -> &'static str {
        "Style/Next"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block", "while", "until", "for"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let iter = if matches!(node.kind(), "block" | "do_block") {
            let Some(call) = node
                .parent()
                .filter(|p| matches!(p.kind(), "call" | "command" | "command_call"))
            else {
                return;
            };
            if !call_iterating(source, call) {
                return;
            }
            node
        } else if matches!(node.kind(), "while" | "until" | "for") {
            node
        } else {
            return;
        };
        let Some(offense) = offense_node(iter, source, config) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(offense.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Next, "cops/style/next");
}


