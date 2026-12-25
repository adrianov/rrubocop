//! Style/AccessModifierDeclarations — group vs inline access modifier style.

pub(crate) mod modifiers;

use tree_sitter::Node;

use crate::cop::style::access_modifier_declarations::modifiers::{
    allowed_by_flags, check_group_style, check_inline_style, in_excluded_parent, modifier_name,
};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct AccessModifierDeclarations;

const MODIFIERS: &[&[u8]] = &[b"private", b"protected", b"public", b"module_function"];

impl Cop for AccessModifierDeclarations {
    fn name(&self) -> &'static str {
        "Style/AccessModifierDeclarations"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        // Bare modifiers (`private` on its own line) parse as `identifier`,
        // not as calls.
        &["call", "command", "identifier"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        MODIFIERS
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if node.kind() == "identifier" && !modifiers::statement_position(node) {
            // An `identifier` only counts as a bare modifier at statement level.
            return;
        }
        let Some(name) = modifier_name(source, node) else {
            return;
        };
        if !MODIFIERS.contains(&name)
            || in_excluded_parent(node)
            || allowed_by_flags(source, node, config)
        {
            return;
        }
        let modifier = String::from_utf8_lossy(name).into_owned();
        if config.get_str("EnforcedStyle", "group") == "group" {
            check_group_style(self, source, node, config, modifier, diagnostics);
        } else {
            check_inline_style(self, source, node, modifier, diagnostics);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cop::CopConfig;
    use crate::testutil::{assert_cop_no_offenses_full_with_config, assert_cop_offenses_full_with_config};

    fn inline_config() -> CopConfig {
        let mut config = CopConfig::default();
        config
            .options
            .insert("EnforcedStyle".into(), serde_yml::Value::from("inline"));
        config
    }

    #[test]
    fn inline_style_offense() {
        assert_cop_offenses_full_with_config(
            &AccessModifierDeclarations,
            b"class Foo\n  private\n  ^^^^^^^ Style/AccessModifierDeclarations: `private` should be inlined in method definitions.\n\n  def bar; end\nend\n",
            inline_config(),
        );
    }

    #[test]
    fn inline_style_clean() {
        assert_cop_no_offenses_full_with_config(
            &AccessModifierDeclarations,
            b"class Foo\n  private def bar; end\nend\n",
            inline_config(),
        );
    }

    #[test]
    fn symbols_allowed_by_default() {
        assert_cop_no_offenses_full_with_config(
            &AccessModifierDeclarations,
            b"class Foo\n  private :bar\n  private *NAMES\n  private attr_reader :baz\n  private alias_method :q, :f\nend\n",
            CopConfig::default(),
        );
    }

    #[test]
    fn symbols_flag_off() {
        let mut config = CopConfig::default();
        config.options.insert(
            "AllowModifiersOnSymbols".into(),
            serde_yml::Value::Bool(false),
        );
        assert_cop_offenses_full_with_config(
            &AccessModifierDeclarations,
            b"class Foo\n  private :bar\n  ^^^^^^^ Style/AccessModifierDeclarations: `private` should not be inlined in method definitions.\nend\n",
            config,
        );
    }

    #[cfg(test)]
    mod fixture_tests {
        use super::super::*;
        crate::cop_fixture_tests!(
            AccessModifierDeclarations,
            "cops/style/access_modifier_declarations"
        );
    }
}
