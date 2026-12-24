//! Performance/CollectionLiteralInLoop — extract Array/Hash literals from loops.

mod detect;
mod literal;
mod loops;
mod methods;

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::emit_opt;
use detect::offense;
use methods::CALL_NAMES;

pub struct CollectionLiteralInLoop;

impl Cop for CollectionLiteralInLoop {
    fn name(&self) -> &'static str {
        "Performance/CollectionLiteralInLoop"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &[
            "call",
            "command",
            "command_call",
            "element_reference",
            "binary",
        ]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        CALL_NAMES
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node, config),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    crate::cop_fixture_tests!(
        CollectionLiteralInLoop,
        "cops/performance/collection_literal_in_loop"
    );

    fn ruby34() -> CopConfig {
        CopConfig {
            options: HashMap::from([(
                "TargetRubyVersion".into(),
                serde_yml::Value::Number(serde_yml::Number::from(3.4)),
            )]),
            ..CopConfig::default()
        }
    }

    fn min_size(n: u64) -> CopConfig {
        CopConfig {
            options: HashMap::from([(
                "MinSize".into(),
                serde_yml::Value::Number(serde_yml::Number::from(n)),
            )]),
            ..CopConfig::default()
        }
    }

    #[test]
    fn min_size_skips_small_literals() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &CollectionLiteralInLoop,
            b"while true\n  [1].include?(e)\n  { foo: :bar }.key?(:foo)\nend\n",
            min_size(2),
        );
    }

    #[test]
    fn ruby34_skips_optimized_array_include() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &CollectionLiteralInLoop,
            b"array.all? do |e|\n  [1, 2, 3].include?(e)\n  [1, 2, 3].include?(\"x\")\n  [1, 2, 3].include?(e.to_s)\nend\n",
            ruby34(),
        );
    }

    #[test]
    fn ruby34_flags_unoptimized_array_include() {
        let source = concat!(
            "array.all? do |e|\n",
            "  [1, 2, 3].include?(1)\n",
            "  ^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.\n",
            "  [1, 2, 3].include?(e.to_s(true))\n",
            "  ^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.\n",
            "  { foo: :bar }.include?(:foo)\n",
            "  ^^^^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Hash literals in loops. It is better to extract it into a local variable or a constant.\n",
            "end\n",
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &CollectionLiteralInLoop,
            source.as_bytes(),
            ruby34(),
        );
    }
}
