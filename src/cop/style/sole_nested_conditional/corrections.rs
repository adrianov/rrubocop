//! Correction assembly for SoleNestedConditional merge edits.

use tree_sitter::Node;

use crate::cop::style::sole_nested_conditional::{condition_of, text};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod edits;

use edits::{
    end_keyword, line_bounds, rewrite_branch_keyword, rewrite_outer_keyword, walk_space_right,
};

type Edit = (usize, usize, String);

/// Guard style merge: `if a && !(b)` on one line.
fn correct_basic_guard(
    source: &SourceFile,
    branch: Node<'_>,
    outer_condition: Node<'_>,
    edits: &mut Vec<Edit>,
) {
    if let Some(text) = text::chainable_condition(source, branch) {
        edits.push((
            outer_condition.end_byte(),
            outer_condition.end_byte(),
            format!(" && {text}"),
        ));
    }
    let branch_condition = condition_of(branch).unwrap();
    edits.push((
        branch.start_byte(),
        walk_space_right(source.as_bytes(), branch_condition.end_byte()),
        String::new(),
    ));
}

fn correct_basic_branch(
    source: &SourceFile,
    node: Node<'_>,
    branch: Node<'_>,
    outer_condition: Node<'_>,
    edits: &mut Vec<Edit>,
) {
    let Some(branch_condition) = condition_of(branch) else {
        return;
    };
    if let Some(text) = text::chainable_condition(source, branch) {
        edits.push((
            branch_condition.start_byte(),
            branch_condition.end_byte(),
            text,
        ));
    }
    edits.push((
        outer_condition.end_byte(),
        branch_condition.start_byte(),
        " && ".into(),
    ));
    if let Some(end) = end_keyword(source, node) {
        let (start, stop) = line_bounds(source, end.start_byte());
        edits.push((start, stop, String::new()));
    }
}

/// Corrections for the outer-basic form (outer `if`/`unless` with a block).
fn correct_basic(
    source: &SourceFile,
    node: Node<'_>,
    branch: Node<'_>,
    edits: &mut Vec<Edit>,
    corrected: &mut Vec<usize>,
) {
    rewrite_outer_keyword(node, edits, corrected);
    let Some(outer_condition) = condition_of(node) else {
        return;
    };
    if let Some(cond_text) = text::chainable_condition(source, node) {
        edits.push((
            outer_condition.start_byte(),
            outer_condition.end_byte(),
            cond_text,
        ));
    }
    if matches!(branch.kind(), "if_modifier" | "unless_modifier") {
        correct_basic_guard(source, branch, outer_condition, edits);
        return;
    }
    correct_basic_branch(source, node, branch, outer_condition, edits);
}

/// Corrections for the outer-modifier form (`do_x if b if a`).
fn correct_modifier_outer(
    source: &SourceFile,
    node: Node<'_>,
    branch: Node<'_>,
    edits: &mut Vec<Edit>,
    corrected: &mut Vec<usize>,
) {
    if let Some(text) = text::chainable_condition(source, node) {
        let branch_condition = condition_of(branch).unwrap();
        rewrite_branch_keyword(branch, edits, corrected);
        edits.push((
            branch_condition.start_byte(),
            branch_condition.start_byte(),
            format!("{text} && "),
        ));
    }
    let outer_condition = condition_of(node).unwrap();
    edits.push((
        node.start_byte(),
        walk_space_right(source.as_bytes(), outer_condition.end_byte()),
        String::new(),
    ));
}

fn push_edit_corrections(corr: &mut Vec<Correction>, edits: &[Edit], cop_name: &'static str) {
    for (start, end, text) in edits {
        corr.push(Correction {
            start: *start,
            end: *end,
            replacement: text.clone(),
            cop_name,
            cop_index: 0,
        });
    }
}

fn move_comments_edits(
    source: &SourceFile,
    node: Node<'_>,
    branch: Node<'_>,
    edits: &mut Vec<Edit>,
) {
    // Move comments living above the inner condition.
    let comments = super::comments_within_branch(source, node, branch);
    if !comments.is_empty() {
        let indent = " ".repeat(source.offset_to_line_col(node.start_byte()).1);
        let text = format!("{}\n{}\n", comments.join("\n"), indent);
        edits.push((node.start_byte(), node.start_byte(), text));
    }
}

pub(super) fn apply_corrections(
    cop_name: &'static str,
    source: &SourceFile,
    node: Node<'_>,
    branch: Node<'_>,
    corr: &mut Vec<Correction>,
    diag: &mut Diagnostic,
) {
    let mut edits = Vec::new();
    let mut corrected = Vec::new();
    move_comments_edits(source, node, branch, &mut edits);
    if matches!(node.kind(), "if_modifier" | "unless_modifier") {
        correct_modifier_outer(source, node, branch, &mut edits, &mut corrected);
    } else {
        correct_basic(source, node, branch, &mut edits, &mut corrected);
    }
    push_edit_corrections(corr, &edits, cop_name);
    diag.corrected = !edits.is_empty();
}
