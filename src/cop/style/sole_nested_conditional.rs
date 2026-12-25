//! Style/SoleNestedConditional — merge a sole nested conditional into the outer condition.

use tree_sitter::Node;

use crate::cop::shared::{collect_comments, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod corrections;
mod text;

use text::{branch_keyword_start, keyword, keyword_len};

pub struct SoleNestedConditional;

fn is_conditional_kind(kind: &str) -> bool {
    matches!(kind, "if" | "unless" | "if_modifier" | "unless_modifier")
}

/// `else?`/`elsif?` — an `else`/`elsif` clause node among the children
/// (rubocop-ast treats an elsif child as `else?` on the outer node).
fn has_else_or_elsif(_source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| matches!(c.kind(), "else" | "elsif"))
}

/// Sole statement of the `then` clause (basic form).
fn then_sole_statement<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let then = node.child_by_field_name("consequence")?;
    let mut cur = then.walk();
    let stmts: Vec<Node<'_>> = then
        .children(&mut cur)
        .filter(|c| c.is_named() && c.kind() != "comment")
        .collect();
    match stmts.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

/// Sole statement of a modifier-form conditional body.
fn modifier_body<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("body")
}

/// The if-branch of a conditional in either form.
fn if_branch<'a>(node: Node<'a>) -> Option<Node<'a>> {
    if matches!(node.kind(), "if" | "unless") {
        then_sole_statement(node)
    } else {
        modifier_body(node)
    }
}

fn condition_of<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("condition")
}

/// Assigned local names in a condition (the condition itself plus descendants).
fn assigned_variables(source: &SourceFile, condition: Node<'_>) -> Vec<Vec<u8>> {
    let mut names = Vec::new();
    let mut collect = |node: Node<'_>| {
        if matches!(node.kind(), "assignment" | "operator_assignment") {
            if let Some(left) = node.child_by_field_name("left") {
                names.push(node_bytes(source, left).to_vec());
            }
        }
    };
    collect(condition);
    crate::cop::shared::for_each_descendant(condition, &mut collect);
    names
}

fn offending_branch(
    source: &SourceFile,
    node: Node<'_>,
    branch: Node<'_>,
    allow_modifier: bool,
) -> Option<(usize, String)> {
    if !is_conditional_kind(branch.kind()) || has_else_or_elsif(source, branch) {
        return None;
    }
    let node_modifier = matches!(node.kind(), "if_modifier" | "unless_modifier");
    let branch_modifier = matches!(branch.kind(), "if_modifier" | "unless_modifier");
    if (node_modifier || branch_modifier) && allow_modifier {
        return None;
    }
    let klen = keyword_len(source, branch);
    let msg = format!(
        "Consider merging nested conditions into outer `{}` conditions.",
        keyword(source, node)
    );
    Some((klen, msg))
}

fn assignment_in_condition_guard(source: &SourceFile, node: Node<'_>, branch: Node<'_>) -> bool {
    let Some(condition) = condition_of(node) else {
        return false;
    };
    if assigned_variables(source, condition).is_empty() {
        return false;
    }
    // Branch condition (either form) reads an assigned variable.
    let Some(branch_condition) = condition_of(branch) else {
        return false;
    };
    let branch_src = node_bytes(source, branch_condition).to_vec();
    assigned_variables(source, condition).contains(&branch_src)
}

fn comment_in_branch(
    source: &SourceFile,
    branch_first: usize,
    branch_last: usize,
    cond_line: usize,
    comment: Node<'_>,
) -> Option<String> {
    let (line, _) = source.offset_to_line_col(comment.start_byte());
    (line >= branch_first && line <= branch_last && line < cond_line).then(|| {
        String::from_utf8_lossy(&source.as_bytes()[comment.start_byte()..comment.end_byte()])
            .into_owned()
    })
}

pub(super) fn comments_within_branch(
    source: &SourceFile,
    node: Node<'_>,
    branch: Node<'_>,
) -> Vec<String> {
    let Some(condition) = condition_of(branch) else {
        return Vec::new();
    };
    let (cond_line, _) = source.offset_to_line_col(condition.start_byte());
    let (branch_first, _) = source.offset_to_line_col(branch.start_byte());
    let (branch_last, _) = source.offset_to_line_col(branch.end_byte().saturating_sub(1));
    collect_comments(node)
        .into_iter()
        .filter_map(|c| comment_in_branch(source, branch_first, branch_last, cond_line, c))
        .collect()
}

/// The sole inner conditional branch, when mergeable: `(branch, klen, msg)`.
fn mergeable_branch<'a>(
    source: &SourceFile,
    node: Node<'a>,
    allow_modifier: bool,
) -> Option<(Node<'a>, usize, String)> {
    let branch = if_branch(node)?;
    if !is_conditional_kind(branch.kind()) || has_else_or_elsif(source, branch) {
        return None;
    }
    if assignment_in_condition_guard(source, node, branch) {
        return None;
    }
    let (klen, msg) = offending_branch(source, node, branch, allow_modifier)?;
    Some((branch, klen, msg))
}

fn branch_anchor(source: &SourceFile, branch: Node<'_>) -> usize {
    branch_keyword_start(source, branch).unwrap_or(branch.start_byte())
}

impl Cop for SoleNestedConditional {
    fn name(&self) -> &'static str {
        "Style/SoleNestedConditional"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "unless", "if_modifier", "unless_modifier"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        // Ternaries and elsif chains are not handled; an outer `else`/`elsif`
        // cannot be merged either.
        if node.kind() == "elsif" || has_else_or_elsif(source, node) {
            return;
        }
        let allow_modifier = config.get_bool("AllowModifier", false);
        let Some((branch, klen, msg)) = mergeable_branch(source, node, allow_modifier) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(branch_anchor(source, branch));
        let mut diag = self.diagnostic(source, line, col, msg);
        diag.highlight_length = klen;
        if let Some(corr) = corrections.as_deref_mut() {
            corrections::apply_corrections(self.name(), source, node, branch, corr, &mut diag);
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SoleNestedConditional, "cops/style/sole_nested_conditional");
}
