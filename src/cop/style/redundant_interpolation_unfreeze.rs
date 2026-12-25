//! Style/RedundantInterpolationUnfreeze — `+"#{x}"` / `"#{x}".dup` are redundant on Ruby 3.0+.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_interpolation_unfreeze.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantInterpolationUnfreeze;

const MSG: &str = "Don't unfreeze interpolated strings as they are already unfrozen.";

fn has_interpolation(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if child.kind() == "interpolation" || has_interpolation(child) {
            return true;
        }
    }
    false
}

struct Offense {
    selector_start: usize,
    selector_len: usize,
    dot_start: Option<usize>,
    dot_len: usize,
}

fn detect(source: &SourceFile, node: Node<'_>) -> Option<Offense> {
    let (receiver, selector) = selector_parts(source, node)?;
    if receiver.kind() != "string" || !has_interpolation(receiver) {
        return None;
    }
    Some(Offense {
        selector_start: selector.0,
        selector_len: selector.1,
        dot_start: selector.2.map(|d| d.0),
        dot_len: selector.2.map(|d| d.1).unwrap_or(0),
    })
}

/// (receiver, (selector start, selector len, optional dot span)).
type Selector<'a> = (Node<'a>, (usize, usize, Option<(usize, usize)>));

fn selector_parts<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Selector<'a>> {
    match node.kind() {
        "call" => dup_selector(source, node),
        "unary" => plus_selector(source, node),
        _ => None,
    }
}

/// `"...".dup` — receiver with its `dup` selector and dot.
fn dup_selector<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Selector<'a>> {
    if !is_bare_dup(source, node) {
        return None;
    }
    let recv = crate::cop::shared::call_receiver(node)?;
    let sel = node.child_by_field_name("method")?;
    Some((recv, (sel.start_byte(), sel.end_byte() - sel.start_byte(), dot_span(node))))
}

/// `dup` with zero arguments.
fn is_bare_dup(source: &SourceFile, node: Node<'_>) -> bool {
    crate::cop::shared::call_method_name(source, node) == Some(b"dup")
        && crate::cop::shared::argument_nodes(node).is_empty()
}

fn dot_span(node: Node<'_>) -> Option<(usize, usize)> {
    node.child_by_field_name("operator")
        .map(|d| (d.start_byte(), d.end_byte() - d.start_byte()))
}

/// `+"..."` — unary plus form.
fn plus_selector<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Selector<'a>> {
    let op = node.child_by_field_name("operator")?;
    if node_bytes(source, op) != b"+" {
        return None;
    }
    let operand = node.child_by_field_name("operand")?;
    Some((operand, (op.start_byte(), op.end_byte() - op.start_byte(), None)))
}

impl Cop for RedundantInterpolationUnfreeze {
    fn name(&self) -> &'static str {
        "Style/RedundantInterpolationUnfreeze"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "unary"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"dup"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        // minimum_target_ruby_version 3.0
        if config.get_f64("TargetRubyVersion", 2.7) < 3.0 {
            return;
        }
        let Some(offense) = detect(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(offense.selector_start);
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        diag.highlight_length = offense.selector_len;
        if push_replace(
            &mut corrections,
            offense.selector_start,
            offense.selector_start + offense.selector_len,
            "",
            self.name(),
        ) {
            diag.corrected = true;
        }
        if let Some(dot_start) = offense.dot_start {
            push_replace(
                &mut corrections,
                dot_start,
                dot_start + offense.dot_len,
                "",
                self.name(),
            );
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ruby(ver: f64) -> CopConfig {
        let mut config = CopConfig::default();
        config
            .options
            .insert("TargetRubyVersion".into(), serde_yml::Value::from(ver));
        config
    }

    #[test]
    fn offense_fixture() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &RedundantInterpolationUnfreeze,
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/cops/style/redundant_interpolation_unfreeze/offense.rb"
            )),
            ruby(3.1),
        );
    }

    #[test]
    fn no_offense_fixture() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &RedundantInterpolationUnfreeze,
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/cops/style/redundant_interpolation_unfreeze/no_offense.rb"
            )),
            ruby(3.1),
        );
    }

    #[test]
    fn quiet_below_ruby_3() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &RedundantInterpolationUnfreeze,
            b"x = +\"#{1} y\"\ny = \"#{2} z\".dup\n",
            ruby(2.7),
        );
    }
}
