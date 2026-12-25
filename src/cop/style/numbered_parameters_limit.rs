//! Style/NumberedParametersLimit — excessive numbered parameters in one block.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, for_each_descendant, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct NumberedParametersLimit;

fn numbered_param_name(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    if node.kind() != "identifier" {
        return None;
    }
    let b = node_bytes(source, node);
    (b.len() == 2 && b[0] == b'_' && b[1].is_ascii_digit() && b[1] != b'0').then(|| b.to_vec())
}

fn distinct_numbered_params(source: &SourceFile, node: Node<'_>) -> usize {
    let mut names: Vec<Vec<u8>> = Vec::new();
    for_each_descendant(node, |n| {
        if let Some(name) = numbered_param_name(source, n) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    });
    names.len()
}

fn whole_span<'a>(source: &SourceFile, node: Node<'a>) -> (usize, usize) {
    if node.kind() == "lambda" {
        (node.start_byte(), node.end_byte())
    } else {
        node.parent().map_or_else(
            || (node.start_byte(), node.end_byte()),
            |p| {
                if call_method_name(source, p).is_some() {
                    (p.start_byte(), p.end_byte())
                } else {
                    (node.start_byte(), node.end_byte())
                }
            },
        )
    }
}

fn lambda_literal<'a>(node: Node<'a>) -> Node<'a> {
    match node.kind() {
        "lambda" => node.child_by_field_name("body").unwrap_or(node),
        _ => node,
    }
}

/// `(max, distinct count)` when the block exceeds the configured `Max`;
/// `None` for named-parameter blocks or blocks within the limit.
fn exceeding_params(
    source: &SourceFile,
    config: &CopConfig,
    node: Node<'_>,
) -> Option<(usize, usize)> {
    let literal = lambda_literal(node);
    if literal.child_by_field_name("parameters").is_some() {
        return None;
    }
    let param_count = distinct_numbered_params(source, literal);
    let max = config.get_usize("Max", 1).min(9);
    (param_count > max).then_some((max, param_count))
}

impl Cop for NumberedParametersLimit {
    fn name(&self) -> &'static str {
        "Style/NumberedParametersLimit"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block", "lambda"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        if config.get_f64("TargetRubyVersion", 2.7) < 2.7 {
            return;
        }
        let Some((max, param_count)) = exceeding_params(source, config, node) else {
            return;
        };
        let parameter = if max > 1 { "parameters" } else { "parameter" };
        let msg =
            format!("Avoid using more than {max} numbered {parameter}; {param_count} detected.");
        let (start, end) = whole_span(source, node);
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, msg);
        diag.highlight_length = end - start;
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        NumberedParametersLimit,
        "cops/style/numbered_parameters_limit"
    );
    fn cfg(key: &str, value: serde_yml::Value) -> CopConfig {
        let mut c = CopConfig::default();
        c.options.insert(key.into(), value);
        c
    }

    #[test]
    fn max_two_allows_two_params_flags_three() {
        let config = cfg("Max", serde_yml::Value::from(2));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &NumberedParametersLimit,
            b"m { _1 + _2 }\n",
            config.clone(),
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &NumberedParametersLimit,
            b"use_multiple_numbered_parameters { _1.call(_2, _3) }\n^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/NumberedParametersLimit: Avoid using more than 2 numbered parameters; 3 detected.\n",
            config,
        );
    }
}
