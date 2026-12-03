//! Style/InvertibleUnlessCondition — prefer `if` with inverted condition.

mod prefer;

use std::collections::HashMap;

use tree_sitter::Node;

use crate::cop::style::heuristics::matches_invertible_unless_condition;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct InvertibleUnlessCondition;

impl Cop for InvertibleUnlessCondition {
    fn name(&self) -> &'static str {
        "Style/InvertibleUnlessCondition"
    }

    fn redundant_disable_audit(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["unless", "unless_modifier"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !matches_invertible_unless_condition(source, node, config) {
            return;
        }
        let Some(condition) = node.child_by_field_name("condition") else {
            return;
        };
        let inverses = inverse_methods(config);
        let prefer = format!(
            "if {}",
            prefer::preferred_condition(source, condition, &inverses)
        );
        let current = format!("unless {}", text(source, condition));
        let msg = format!("Prefer `{prefer}` over `{current}`.");
        let (line, col) = source.offset_to_line_col(
            unless_keyword_start(node).unwrap_or(node.start_byte()),
        );
        diagnostics.push(self.diagnostic(source, line, col, msg));
    }
}

fn unless_keyword_start(node: Node<'_>) -> Option<usize> {
    node.children(&mut node.walk())
        .find(|child| child.kind() == "unless" && !child.is_named())
        .map(|keyword| keyword.start_byte())
}

fn inverse_methods(config: &CopConfig) -> HashMap<&str, &str> {
    config
        .options
        .get("InverseMethods")
        .and_then(serde_yml::Value::as_mapping)
        .map(|map| {
            map.iter()
                .filter_map(|(k, v)| {
                    Some((
                        k.as_str()?.trim_start_matches(':'),
                        v.as_str()?.trim_start_matches(':'),
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn text(source: &SourceFile, node: Node<'_>) -> String {
    node.utf8_text(source.as_bytes())
        .unwrap_or("")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORE_INVERSE_METHODS: &str = ":!=: :==
:>: :<=
:<=: :>
:<: :>=
:>=: :<
:!~: :=~
:zero?: :nonzero?
:nonzero?: :zero?
:any?: :none?
:none?: :any?
:even?: :odd?
:odd?: :even?
";

    fn merged_inverse_methods_yaml() -> String {
        let mut yaml = CORE_INVERSE_METHODS.to_string();
        yaml.push_str(
            ":present?: :blank?\n:blank?: :present?\n:include?: :exclude?\n:exclude?: :include?\n",
        );
        yaml
    }

    fn config_with_inverse_methods(yaml: &str) -> CopConfig {
        let mut config = CopConfig::default();
        config.options.insert(
            "InverseMethods".to_string(),
            serde_yml::from_str(yaml).expect("parse InverseMethods"),
        );
        config
    }

    #[test]
    fn offense_fixture() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &InvertibleUnlessCondition,
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/cops/style/invertible_unless_condition/offense.rb"
            )),
            config_with_inverse_methods(&merged_inverse_methods_yaml()),
        );
    }

    #[test]
    fn no_offense_fixture() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &InvertibleUnlessCondition,
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/cops/style/invertible_unless_condition/no_offense.rb"
            )),
            config_with_inverse_methods(&merged_inverse_methods_yaml()),
        );
    }

    #[test]
    fn include_is_not_invertible_without_active_support_methods() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &InvertibleUnlessCondition,
            b"foo unless x.include?(y)\n",
            config_with_inverse_methods(CORE_INVERSE_METHODS),
        );
    }

    #[test]
    fn project_defined_inverse_methods_apply() {
        let source = concat!(
            "foo unless x.writable?\n",
            "    ^^^^^ Style/InvertibleUnlessCondition: Prefer `if x.readonly?` over `unless x.writable?`.\n",
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &InvertibleUnlessCondition,
            source.as_bytes(),
            config_with_inverse_methods(r#":writable?: :readonly?"#),
        );
    }
}
