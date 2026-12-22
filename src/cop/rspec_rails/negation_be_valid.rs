//! RSpecRails/NegationBeValid — prefer `not_to be_valid` or `to be_invalid`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{argument_nodes, call_method_name, method_node, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct NegationBeValid;

impl Cop for NegationBeValid {
    fn name(&self) -> &'static str {
        "RSpecRails/NegationBeValid"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to", b"not_to", b"to_not"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((matcher_node, want_runner, want_matcher)) = offense(source, node, config) else {
            return;
        };
        report(
            self,
            source,
            node,
            matcher_node,
            want_runner,
            want_matcher,
            diagnostics,
            &mut corrections,
        );
    }
}

fn matcher_name<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    if node.kind() == "identifier" {
        Some(node_bytes(source, node))
    } else {
        call_method_name(source, node)
    }
}

fn offense<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<(Node<'a>, &'static str, &'static str)> {
    let runner = call_method_name(source, node)?;
    if !matches!(runner, b"to" | b"not_to" | b"to_not") {
        return None;
    }
    let matcher_node = argument_nodes(node).into_iter().next()?;
    let matcher = matcher_name(source, matcher_node)?;
    let style = config.get_str("EnforcedStyle", "not_to");
    if style == "be_invalid" {
        (runner != b"to" && matcher == b"be_valid").then_some((matcher_node, "to", "be_invalid"))
    } else {
        (runner == b"to" && matcher == b"be_invalid").then_some((matcher_node, "not_to", "be_valid"))
    }
}

fn report(
    cop: &NegationBeValid,
    source: &SourceFile,
    parent: Node<'_>,
    matcher_node: Node<'_>,
    want_runner: &str,
    want_matcher: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let run = method_node(parent).unwrap_or(parent);
    let meth = method_node(matcher_node).unwrap_or(matcher_node);
    let (line, col) = source.offset_to_line_col(run.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Use `expect(...).{want_runner} {want_matcher}`."),
    );
    diag.highlight_length = meth.end_byte() - run.start_byte();
    if apply(cop, run, meth, want_runner, want_matcher, corrections) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn apply(
    cop: &NegationBeValid,
    run: Node<'_>,
    meth: Node<'_>,
    want_runner: &str,
    want_matcher: &str,
    corrections: &mut Option<&mut Vec<Correction>>,
) -> bool {
    let a = push_replace(
        corrections,
        run.start_byte(),
        run.end_byte(),
        want_runner,
        cop.name(),
    );
    let b = push_replace(
        corrections,
        meth.start_byte(),
        meth.end_byte(),
        want_matcher,
        cop.name(),
    );
    a && b
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NegationBeValid, "cops/rspec_rails/negation_be_valid");

    #[test]
    fn autocorrects_default_style() {
        assert_eq!(corrected("expect(foo).to be_invalid\n"), "expect(foo).not_to be_valid\n");
    }

    fn collect_corrs(src: &str) -> Vec<crate::correction::Correction> {
        let source = SourceFile::from_bytes("t_spec.rb", src.as_bytes().to_vec());
        let tree = crate::parse::parse_ruby(&source).unwrap();
        let mut corrs = Vec::new();
        crate::cop::walker::BatchedWalker::new(vec![&NegationBeValid], vec![&CopConfig::default()])
            .walk(&source, tree.root_node(), &mut Vec::new(), Some(&mut corrs));
        corrs
    }

    fn corrected(src: &str) -> String {
        let out = crate::correction::CorrectionSet::from_vec(collect_corrs(src)).apply(src.as_bytes());
        String::from_utf8(out).unwrap()
    }
}
