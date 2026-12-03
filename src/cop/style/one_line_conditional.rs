//! Style/OneLineConditional — single-line `if/then/else/end`.

use tree_sitter::Node;

use crate::cop::shared::{node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct OneLineConditional;

const MSG_TERNARY: &str =
    "Favor the ternary operator (`?:`) over single-line `{}/then/else/end` constructs.";
const MSG_MULTILINE: &str =
    "Favor multi-line `{}` over single-line `{}/then/else/end` constructs.";

impl Cop for OneLineConditional {
    fn name(&self) -> &'static str {
        "Style/OneLineConditional"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "unless"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !offense_candidate(node) {
            return;
        }
        let kw = if node.kind() == "unless" { "unless" } else { "if" };
        let multiline =
            config.get_bool("AlwaysCorrectToMultiline", false) || cannot_replace_to_ternary(node);
        let msg = build_msg(kw, multiline);
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        if !multiline && apply_ternary(self, source, node, &mut corrections) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

fn offense_candidate(node: Node<'_>) -> bool {
    is_single_line(node)
        && else_branch(node).is_some()
        && !is_elsif(node)
        && !then_is_begin(node)
}

fn build_msg(kw: &str, multiline: bool) -> String {
    if multiline {
        MSG_MULTILINE.replacen("{}", kw, 1).replacen("{}", kw, 1)
    } else {
        MSG_TERNARY.replacen("{}", kw, 1)
    }
}

fn apply_ternary(
    cop: &OneLineConditional,
    source: &SourceFile,
    node: Node<'_>,
    corrections: &mut Option<&mut Vec<Correction>>,
) -> bool {
    let Some(repl) = ternary_replacement(source, node) else {
        return false;
    };
    push_replace(
        corrections,
        node.start_byte(),
        node.end_byte(),
        repl,
        cop.name(),
    )
}

fn is_single_line(node: Node<'_>) -> bool {
    node.start_position().row == node.end_position().row
}

fn is_elsif(node: Node<'_>) -> bool {
    node.kind() == "elsif"
        || node
            .parent()
            .is_some_and(|p| matches!(p.kind(), "else" | "elsif"))
}

fn then_is_begin(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    let Some(then_n) = node.children(&mut cur).find(|c| c.kind() == "then") else {
        return false;
    };
    named_stmt_count(then_n) >= 2
}

fn cannot_replace_to_ternary(node: Node<'_>) -> bool {
    else_branch(node).is_some_and(|e| {
        matches!(e.kind(), "if" | "unless" | "elsif") || named_stmt_count(e) >= 2
    })
}

fn named_stmt_count(node: Node<'_>) -> usize {
    if !matches!(node.kind(), "then" | "else") {
        return 1;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| !matches!(c.kind(), "then" | "else"))
        .count()
}

fn then_body(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    let then_n = node.children(&mut cur).find(|c| c.kind() == "then")?;
    let mut tcur = then_n.walk();
    then_n
        .named_children(&mut tcur)
        .find(|c| c.kind() != "then")
        .or(Some(then_n))
}

fn else_branch(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    let else_n = node.children(&mut cur).find(|c| c.kind() == "else")?;
    let mut ecur = else_n.walk();
    else_n
        .named_children(&mut ecur)
        .find(|c| c.kind() != "else")
}

fn ternary_replacement(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let cond = condition_text(source, node);
    let then_c = then_body(node)
        .map(|n| expr_replacement(source, n))
        .unwrap_or_else(|| "nil".to_string());
    let else_c = else_branch(node)
        .map(|n| expr_replacement(source, n))
        .unwrap_or_else(|| "nil".to_string());
    let (t, e) = if node.kind() == "unless" {
        (else_c, then_c)
    } else {
        (then_c, else_c)
    };
    Some(format!("{cond} ? {t} : {e}"))
}

fn condition_text(source: &SourceFile, node: Node<'_>) -> String {
    let mut cur = node.walk();
    let mut after_kw = false;
    for child in node.children(&mut cur) {
        if !after_kw {
            if matches!(child.kind(), "if" | "unless") && !child.is_named() {
                after_kw = true;
            }
            continue;
        }
        if child.kind() == "then" {
            break;
        }
        if child.is_named() {
            return node_text(source, child);
        }
    }
    String::new()
}

fn expr_replacement(source: &SourceFile, node: Node<'_>) -> String {
    let text = node_text(source, node);
    if needs_parens(node) {
        format!("({text})")
    } else {
        text
    }
}

fn needs_parens(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "binary" | "if" | "unless" | "assignment" | "operator_assignment"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(OneLineConditional, "cops/style/one_line_conditional");
}
