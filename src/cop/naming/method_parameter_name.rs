//! Naming/MethodParameterName — uncommunicative method parameter names.
//!
//! Reference: rubocop 1.77.0 Naming/MethodParameterName + UncommunicativeName mixin.

use tree_sitter::Node;

use crate::cop::naming::block_parameter_name::{METHOD_DEFAULT_ALLOWED, check_uncommunicative_params, name_rules};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MethodParameterName;

impl Cop for MethodParameterName {
    fn name(&self) -> &'static str {
        "Naming/MethodParameterName"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method", "singleton_method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(params) = node.child_by_field_name("parameters") else {
            return;
        };
        let rules = name_rules(config, 3, METHOD_DEFAULT_ALLOWED);
        check_uncommunicative_params(
            self,
            source,
            params,
            "method parameter",
            &rules,
            diagnostics,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MethodParameterName, "cops/naming/method_parameter_name");

    fn config_with(options: Vec<(&str, serde_yml::Value)>) -> CopConfig {
        let mut config = CopConfig::default();
        for (k, v) in options {
            config.options.insert(k.into(), v);
        }
        config
    }

    #[test]
    fn default_allowed_short_names_pass() {
        crate::testutil::assert_cop_no_offenses_full(
            &MethodParameterName,
            b"def m(id, db, io, to, os, ip, of, on, as, at, by, cc, if, in, pp)\n  1\nend",
        );
    }

    #[test]
    fn min_length_and_allow_nums_options() {
        let config = config_with(vec![
            ("MinNameLength", serde_yml::Value::Number(4.into())),
            ("AllowNamesEndingInNumbers", serde_yml::Value::Bool(false)),
        ]);
        crate::testutil::assert_cop_offenses_full_with_config(
            &MethodParameterName,
            b"def v(num1)\n      ^^^^ Naming/MethodParameterName: Do not end method parameter with a number.\n  num1\nend",
            config,
        );
    }

    #[test]
    fn forbidden_names_option() {
        let config = config_with(vec![(
            "ForbiddenNames",
            serde_yml::Value::Sequence(vec!["foo1".into()]),
        )]);
        crate::testutil::assert_cop_offenses_full_with_config(
            &MethodParameterName,
            b"def r(foo1)\n      ^^^^ Naming/MethodParameterName: Do not use foo1 as a name for a method parameter.\n  foo1\nend",
            config,
        );
    }

    #[test]
    fn singleton_method_params_checked() {
        crate::testutil::assert_cop_offenses_full(
            &MethodParameterName,
            b"class X\n  def self.bar(varOne)\n               ^^^^^^^ Naming/MethodParameterName: Only use lowercase characters for method parameter.\n    varOne\n  end\nend",
        );
    }

    #[test]
    fn splat_and_kwrest_ranges_cover_sigils() {
        // Capitalized parameter names are invalid Ruby (`formal argument
        // cannot be a constant`), so length offenses carry the splat checks.
        crate::testutil::assert_cop_offenses_full(
            &MethodParameterName,
            b"def s(*ab, **cd)\n      ^^^ Naming/MethodParameterName: Method parameter must be at least 3 characters long.\n           ^^^^ Naming/MethodParameterName: Method parameter must be at least 3 characters long.\n  1\nend",
        );
    }
}
