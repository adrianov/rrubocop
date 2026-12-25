//! Style/FloatDivision — enforce a single `.to_f` coercion (or `fdiv`).

use tree_sitter::Node;

use crate::cop::shared::call_receiver;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct FloatDivision;

const COP: &str = "Style/FloatDivision";

fn message(style: &str) -> &'static str {
    match style {
        "left_coerce" => "Prefer using `.to_f` on the left side.",
        "right_coerce" => "Prefer using `.to_f` on the right side.",
        "fdiv" => "Prefer using `fdiv` for float divisions.",
        _ => "Prefer using `.to_f` on one side only.",
    }
}

fn is_binary_div(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "binary" {
        return false;
    }
    node.child_by_field_name("operator")
        .map(|op| node_bytes_of(source, op) == b"/")
        .unwrap_or(false)
}

fn node_bytes_of<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    &source.as_bytes()[node.start_byte()..node.end_byte()]
}

/// Receiver-carrying `.to_f` call (reference `to_f_method?`).
fn is_to_f(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command")
        && call_receiver(node).is_some()
        && node_text_method(source, node) == Some(b"to_f")
}

fn node_text_method<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let m = node.child_by_field_name("method")?;
    Some(&source.as_bytes()[m.start_byte()..m.end_byte()])
}

fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

fn insert_to_f(node: Node<'_>, corr: &mut Vec<Correction>) {
    corr.push(Correction {
        start: node.end_byte(),
        end: node.end_byte(),
        replacement: ".to_f".into(),
        cop_name: COP,
        cop_index: 0,
    });
}

fn strip_to_f(node: Node<'_>, corr: &mut Vec<Correction>) {
    // Remove `.to_f` — from receiver end through selector end.
    if let Some(recv) = call_receiver(node) {
        corr.push(Correction {
            start: recv.end_byte(),
            end: node.end_byte(),
            replacement: String::new(),
            cop_name: COP,
            cop_index: 0,
        });
    }
}

fn fdiv_side(source: &SourceFile, node: Node<'_>, tof: bool) -> String {
    if tof {
        call_receiver(node)
            .map(|r| text(source, r))
            .unwrap_or_default()
    } else {
        text(source, node)
    }
}

fn correct(
    source: &SourceFile,
    style: &str,
    node: Node<'_>,
    left: Node<'_>,
    left_tof: bool,
    right: Node<'_>,
    right_tof: bool,
    corr: &mut Vec<Correction>,
) {
    match style {
        "left_coerce" | "single_coerce" => {
            if !left_tof {
                insert_to_f(left, corr);
            }
            if right_tof {
                strip_to_f(right, corr);
            }
        }
        "right_coerce" => {
            if left_tof {
                strip_to_f(left, corr);
            }
            if !right_tof {
                insert_to_f(right, corr);
            }
        }
        _ => fdiv_correction(source, node, left, left_tof, right, right_tof, corr),
    }
}

/// `x / y` → `recv.fdiv(arg)` replacement.
fn fdiv_correction(
    source: &SourceFile,
    node: Node<'_>,
    left: Node<'_>,
    left_tof: bool,
    right: Node<'_>,
    right_tof: bool,
    corr: &mut Vec<Correction>,
) {
    let recv = fdiv_side(source, left, left_tof);
    let mut arg = fdiv_side(source, right, right_tof);
    if !right_tof
        && matches!(
            right.kind(),
            "binary" | "call" | "command" | "command_call" | "conditional"
        )
    {
        arg = format!("({arg})");
    }
    corr.push(Correction {
        start: node.start_byte(),
        end: node.end_byte(),
        replacement: format!("{recv}.fdiv({arg})"),
        cop_name: COP,
        cop_index: 0,
    });
}

/// Whether the configured style flags this coercion state.
fn offenses(style: &str, left_tof: bool, right_tof: bool) -> bool {
    match style {
        "left_coerce" => right_tof,
        "right_coerce" => left_tof,
        "single_coerce" => left_tof && right_tof,
        "fdiv" => left_tof || right_tof,
        _ => false,
    }
}

impl Cop for FloatDivision {
    fn name(&self) -> &'static str {
        "Style/FloatDivision"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if !is_binary_div(source, node) {
            return;
        }
        let Some(left) = node.child_by_field_name("left") else {
            return;
        };
        let Some(right) = node.child_by_field_name("right") else {
            return;
        };
        let left_tof = is_to_f(source, left);
        let right_tof = is_to_f(source, right);
        let style = config.get_str("EnforcedStyle", "single_coerce");
        if !offenses(style, left_tof, right_tof) {
            return;
        }
        report(
            self,
            source,
            node,
            style,
            left,
            left_tof,
            right,
            right_tof,
            corrections,
            diagnostics,
        );
    }
}

/// Diagnostic + style-specific correction for the flagged division.
fn report(
    cop: &FloatDivision,
    source: &SourceFile,
    node: Node<'_>,
    style: &str,
    left: Node<'_>,
    left_tof: bool,
    right: Node<'_>,
    right_tof: bool,
    corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message(style).to_string());
    if let Some(corr) = corrections {
        correct(source, style, node, left, left_tof, right, right_tof, corr);
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FloatDivision, "cops/style/float_division");

    fn style(name: &str) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("EnforcedStyle".into(), serde_yml::Value::from(name));
        cfg
    }

    #[test]
    fn fdiv_style_flags_any_coercion() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &FloatDivision,
            b"a / b.to_f\n^^^^^^^^^^^ Style/FloatDivision: Prefer using `fdiv` for float divisions.\na.to_f / b\n^^^^^^^^^^^ Style/FloatDivision: Prefer using `fdiv` for float divisions.\n",
            style("fdiv"),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(&FloatDivision, b"a.fdiv(b)\n", style("fdiv"));
    }

    #[test]
    fn left_coerce_style_flags_right_coerced() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &FloatDivision,
            b"a / b.to_f\n^^^^^^^^^^^ Style/FloatDivision: Prefer using `.to_f` on the left side.\n",
            style("left_coerce"),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(&FloatDivision, b"a.to_f / b\n", style("left_coerce"));
    }

    #[test]
    fn right_coerce_style_flags_left_coerced() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &FloatDivision,
            b"a.to_f / b\n^^^^^^^^^^^ Style/FloatDivision: Prefer using `.to_f` on the right side.\n",
            style("right_coerce"),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(&FloatDivision, b"a / b.to_f\n", style("right_coerce"));
    }

    #[test]
    fn single_coerce_allows_one_side() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &FloatDivision,
            b"a.to_f / b\na / b.to_f\n",
            style("single_coerce"),
        );
    }
}
