//! Style/EmptyStringInsideInterpolation — no empty strings inside interpolation.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/empty_string_inside_interpolation.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyStringInsideInterpolation;

const MSG_TERNARY: &str = "Do not return empty strings in string interpolation.";
const MSG_TRAILING_CONDITIONAL: &str = "Do not use trailing conditionals in string interpolation.";

/// (condition, consequent, alternative) of a ternary `cond ? a : b`.
fn ternary_parts<'a>(node: Node<'a>) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    if node.kind() != "conditional" {
        return None;
    }
    let mut cursor = node.walk();
    let mut named = node.children(&mut cursor).filter(|c| c.is_named());
    let cond = field_or_next(node, "condition", &mut named)?;
    let cons = field_or_next(node, "consequence", &mut named)?;
    let alt = field_or_next(node, "alternative", &mut named)?;
    Some((cond, cons, alt))
}

/// Field lookup falling back to the next named sibling (unfielded grammars).
fn field_or_next<'a>(
    node: Node<'a>,
    field: &str,
    named: &mut impl Iterator<Item = Node<'a>>,
) -> Option<Node<'a>> {
    node.child_by_field_name(field).or_else(|| named.next())
}

/// Empty-string outcome: `nil` literal or `''`.
fn empty_branch(source: &SourceFile, branch: Node<'_>) -> bool {
    match branch.kind() {
        "nil" => true,
        "string" => {
            let mut cur = branch.walk();
            branch
                .children(&mut cur)
                .filter(|c| c.kind() == "string_content")
                .all(|c| node_bytes(source, c).is_empty())
                && branch.named_child_count() == 0
        }
        _ => false,
    }
}

impl Cop for EmptyStringInsideInterpolation {
    fn name(&self) -> &'static str {
        "Style/EmptyStringInsideInterpolation"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["interpolation"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let style = config.get_str("EnforcedStyle", "trailing_conditional");
        let mut corr = corrections;
        for child in node.children(&mut node.walk()) {
            if !child.is_named() {
                continue;
            }
            if style == "trailing_conditional" {
                check_trailing_conditional(self, source, child, diagnostics, &mut corr);
            } else if style == "ternary" && is_modifier_form_ts(source, child) {
                check_ternary_style(self, source, node, child, diagnostics, &mut corr);
            }
        }
    }
}

fn is_modifier_form_ts(_source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "if_modifier" | "unless_modifier")
}

fn check_trailing_conditional(
    cop: &EmptyStringInsideInterpolation,
    source: &SourceFile,
    child: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some((cond, cons, alt)) = ternary_parts(child) else {
        return;
    };
    let (outcome, keyword) = if empty_branch(source, cons) {
        (node_bytes(source, alt), "unless")
    } else if empty_branch(source, alt) {
        (node_bytes(source, cons), "if")
    } else {
        return;
    };
    let replacement = format!(
        "{} {} {}",
        String::from_utf8_lossy(outcome),
        keyword,
        String::from_utf8_lossy(node_bytes(source, cond))
    );
    report(cop, source, child, MSG_TERNARY, &replacement, diagnostics, corrections);
}

fn check_ternary_style(
    cop: &EmptyStringInsideInterpolation,
    source: &SourceFile,
    interpolation: Node<'_>,
    if_node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(cond) = if_node.child_by_field_name("condition") else {
        return;
    };
    let Some(cons) = if_node.child_by_field_name("body") else {
        return;
    };
    let unless_form = if_node.kind() == "unless_modifier";
    let ternary_component = if unless_form {
        format!("'' : {}", String::from_utf8_lossy(node_bytes(source, cons)))
    } else {
        format!("{} : ''", String::from_utf8_lossy(node_bytes(source, cons)))
    };
    let replacement = format!(
        "#{{{}}}",
        format!(
            "{} ? {}",
            String::from_utf8_lossy(node_bytes(source, cond)),
            ternary_component
        )
    );
    report(
        cop,
        source,
        interpolation,
        MSG_TRAILING_CONDITIONAL,
        &replacement,
        diagnostics,
        corrections,
    );
}

fn report(
    cop: &EmptyStringInsideInterpolation,
    source: &SourceFile,
    node: Node<'_>,
    msg: &str,
    replacement: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg.to_string());
    diag.highlight_length = node.end_byte() - node.start_byte();
    if push_replace(
        corrections,
        node.start_byte(),
        node.end_byte(),
        replacement,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        EmptyStringInsideInterpolation,
        "cops/style/empty_string_inside_interpolation"
    );

    fn config(style: &str) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("EnforcedStyle".into(), serde_yml::Value::from(style));
        cfg
    }

    #[test]
    fn ternary_style_flags_modifier_conditions() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &EmptyStringInsideInterpolation,
            b"\"#{'foo' if cond}\"\n ^^ Style/EmptyStringInsideInterpolation: Do not use trailing conditionals in string interpolation.\n\"#{'foo' unless cond}\"\n ^^ Style/EmptyStringInsideInterpolation: Do not use trailing conditionals in string interpolation.\n",
            config("ternary"),
        );
    }

    #[test]
    fn ternary_style_accepts_ternaries() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &EmptyStringInsideInterpolation,
            b"\"#{cond ? 'foo' : ''}\"\n",
            config("ternary"),
        );
    }
}
