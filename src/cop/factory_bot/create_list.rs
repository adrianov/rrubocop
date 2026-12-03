//! FactoryBot/CreateList — prefer `create_list` (or `n.times`) for repeated creates.

mod detect;
mod helpers;
mod nodes;

use tree_sitter::Node;

use detect::{check_array, check_block, check_n_times};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct CreateList;

impl Cop for CreateList {
    fn name(&self) -> &'static str {
        "FactoryBot/CreateList"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "array"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"times", b"map", b"new", b"create_list"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        let style = config.get_str("EnforcedStyle", "create_list");
        if node.kind() == "array" {
            check_array(self, source, node, style, diagnostics);
            return;
        }
        if style == "create_list" {
            check_block(self, source, node, diagnostics);
        } else {
            check_n_times(self, source, node, diagnostics);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(CreateList, "cops/factory_bot/create_list");

    #[test]
    fn n_times_style_fixtures() {
        let mut cfg = CopConfig::default();
        cfg.options.insert(
            "EnforcedStyle".into(),
            serde_yml::Value::String("n_times".into()),
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &CreateList,
            include_bytes!(
                "../../../tests/fixtures/cops/factory_bot/create_list/n_times_offense.rb"
            ),
            cfg.clone(),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &CreateList,
            include_bytes!(
                "../../../tests/fixtures/cops/factory_bot/create_list/n_times_no_offense.rb"
            ),
            cfg,
        );
    }
}
