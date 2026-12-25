//! Style/RedundantCondition — synonymous if/ternary branches → `||`.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_condition.rb

mod branches;
mod correction;
mod offense;
mod sources;

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig, Diagnostic};
use crate::correction::Correction;
use crate::parse::source::SourceFile;

use branches::{branches, same_source, src_of};
use correction::{correct, Edit};
use offense::{else_single_line, node_has_comment, synonymous};

pub struct RedundantCondition;

const MSG: &str = "Use double pipes `||` instead.";
const MSG_REDUNDANT_CONDITION: &str = "This condition is not needed.";

/// Anonymous `?`/`:` tokens of a `conditional` node.
pub(crate) fn question_colon(node: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    let mut q = None;
    let mut c = None;
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if !child.is_named() {
            match child.kind() {
                "?" => q = Some(child),
                ":" => c = Some(child),
                _ => {}
            }
        }
    }
    Some((q?, c?))
}

type Detection = (usize, usize, &'static str, Vec<Edit>);

fn offense_form(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Detection> {
    let (condition, if_br, alternative) = branches(source, node)?;
    let Some(else_br) = alternative else {
        return no_else_form(source, node, condition, if_br);
    };
    else_form(source, node, condition, if_br, else_br, config)
}

/// `if b; b; end` — condition is its own branch.
fn no_else_form(
    source: &SourceFile,
    node: Node<'_>,
    condition: Node<'_>,
    if_br: Node<'_>,
) -> Option<Detection> {
    if !same_source(source, condition, if_br) {
        return None;
    }
    let correction = if node_has_comment(node) {
        Vec::new()
    } else {
        vec![(node.start_byte(), node.end_byte(), src_of(source, if_br))]
    };
    Some((
        node.start_byte(),
        node.end_byte(),
        MSG_REDUNDANT_CONDITION,
        correction,
    ))
}

fn else_form(
    source: &SourceFile,
    node: Node<'_>,
    condition: Node<'_>,
    if_br: Node<'_>,
    else_br: Node<'_>,
    config: &CopConfig,
) -> Option<Detection> {
    if !branch_form_detected(source, node, condition, if_br, else_br, config) {
        return None;
    }
    let ternary = node.kind() == "conditional";
    let method_form = branches::branches_have_method(source, if_br, else_br);
    let (range_start, range_end) = offense_range(node, ternary, method_form)?;
    let correction = if node_has_comment(node) {
        Vec::new()
    } else {
        correct(source, node, condition, if_br, else_br, ternary, method_form)
    };
    Some((range_start, range_end, MSG, correction))
}

fn branch_form_detected(
    source: &SourceFile,
    node: Node<'_>,
    condition: Node<'_>,
    if_br: Node<'_>,
    else_br: Node<'_>,
    config: &CopConfig,
) -> bool {
    if branches::branch_is_nested_control(&else_br) || branches::is_hash_key_assignment(else_br) {
        return false;
    }
    if !synonymous(source, node, condition, if_br, else_br, config) {
        return false;
    }
    // Multi-line `else` bodies only convert in ternary form.
    node.kind() == "conditional" || else_single_line(else_br)
}

fn offense_range(node: Node<'_>, ternary: bool, method_form: bool) -> Option<(usize, usize)> {
    if ternary && !method_form {
        let (q, colon) = question_colon(node)?;
        return Some((q.start_byte(), colon.end_byte()));
    }
    Some((node.start_byte(), node.end_byte()))
}

impl Cop for RedundantCondition {
    fn name(&self) -> &'static str {
        "Style/RedundantCondition"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "conditional"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((range_start, range_end, message, edits)) = offense_form(source, node, config)
        else {
            return;
        };
        let (line, col) = source.offset_to_line_col(range_start);
        let mut diag = self.diagnostic(source, line, col, message.to_string());
        diag.highlight_length = range_end - range_start;
        for (s, e, text) in edits {
            if push_replace(&mut corrections, s, e, text, self.name()) {
                diag.corrected = true;
            }
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantCondition, "cops/style/redundant_condition");
}
