//! Rails/InverseOf — associations that need an explicit `:inverse_of`.

mod detect;
mod options;

use tree_sitter::Node;

use crate::cop::shared::method_node;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use detect::{ASSOC, should_report};

pub struct InverseOf;

impl Cop for InverseOf {
    fn name(&self) -> &'static str {
        "Rails/InverseOf"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/app/models/**/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        ASSOC
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(msg) = should_report(source, node, config) else {
            return;
        };
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg.to_string());
        diag.highlight_length = meth.end_byte().saturating_sub(meth.start_byte()).max(1);
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::assert_cop_no_offenses_full_with_config;

    crate::cop_fixture_tests!(InverseOf, "cops/rails/inverse_of");

    fn rails_ver(v: f64) -> CopConfig {
        let mut config = CopConfig::default();
        config.options.insert(
            "TargetRailsVersion".into(),
            serde_yml::Value::Number(serde_yml::Number::from(v)),
        );
        config
    }

    #[test]
    fn as_option_ok_on_rails_52() {
        assert_cop_no_offenses_full_with_config(
            &InverseOf,
            b"has_many :pictures, as: :imageable\n",
            rails_ver(5.2),
        );
    }

    #[test]
    fn ignore_scopes_skips_lambda() {
        let mut config = CopConfig::default();
        config
            .options
            .insert("IgnoreScopes".into(), serde_yml::Value::Bool(true));
        assert_cop_no_offenses_full_with_config(
            &InverseOf,
            b"has_many :foo, -> () { where(bar: true) }\n",
            config,
        );
    }
}
