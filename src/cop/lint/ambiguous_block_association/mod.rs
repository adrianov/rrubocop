//! Lint/AmbiguousBlockAssociation — unparenthesized param with a brace block,
//! and `do…end` that binds to the outer call instead of an enumerable in the args.

mod detect;
mod util;

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct AmbiguousBlockAssociation;

impl Cop for AmbiguousBlockAssociation {
    fn name(&self) -> &'static str {
        "Lint/AmbiguousBlockAssociation"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        detect::check_brace(self, source, node, config, diagnostics, &mut corrections);
        detect::check_do_end(self, source, node, config, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cop::walker::BatchedWalker;
    use crate::correction::CorrectionSet;
    use crate::testutil::run_cop_full;

    crate::cop_fixture_tests!(
        AmbiguousBlockAssociation,
        "cops/lint/ambiguous_block_association"
    );

    fn collect_corrs(src: &str) -> Vec<Correction> {
        let source = SourceFile::from_bytes("t.rb", src.into());
        let tree = crate::parse::parse_ruby(&source).expect("parse");
        let mut corrs = Vec::new();
        BatchedWalker::new(
            vec![&AmbiguousBlockAssociation],
            vec![&CopConfig::default()],
        )
        .walk(
            &source,
            tree.root_node(),
            &mut Vec::new(),
            Some(&mut corrs),
        );
        corrs
    }

    fn corrected(src: &str) -> String {
        String::from_utf8_lossy(&CorrectionSet::from_vec(collect_corrs(src)).apply(src.as_bytes()))
            .into_owned()
    }

    #[test]
    fn autocorrect_wraps_param() {
        assert_eq!(
            corrected("expect { order.expire }.to change { order.events }\n"),
            "expect { order.expire }.to(change { order.events })\n"
        );
        assert_eq!(
            corrected("expect { x }.not_to change { y }\n"),
            "expect { x }.not_to(change { y })\n"
        );
        assert_eq!(
            corrected("some_method a { |el| puts el }\n"),
            "some_method(a { |el| puts el })\n"
        );
        assert_eq!(
            corrected("foo a, b { |x| x }\n"),
            "foo(a, b { |x| x })\n"
        );
    }

    #[test]
    fn do_end_offense_is_not_correctable() {
        let diags = run_cop_full(
            &AmbiguousBlockAssociation,
            b"render json: queries.map do |q|\n  q\nend\n",
        );
        assert_eq!(diags.len(), 1, "{diags:?}");
        assert!(!diags[0].correctable, "{diags:?}");
    }
}
