//! RSpecRails/TravelAround — prefer `before { travel }` over traveling in `around`.

mod detect;

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{method_node, node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;
use detect::{TRAVEL, block_pass_lvar, surrounding_around, travel_block};

pub struct TravelAround;

const MSG: &str = "Prefer to travel in `before` rather than `around`.";

fn send_src(source: &SourceFile, call: Node<'_>, block: Node<'_>) -> String {
    let bytes = &source.as_bytes()[call.start_byte()..block.start_byte()];
    String::from_utf8_lossy(bytes).trim_end().to_string()
}

fn first_line(source: &SourceFile, start: usize, end: usize) -> usize {
    source.as_bytes()[start..end]
        .iter()
        .position(|&b| b == b'\n')
        .unwrap_or(end - start)
        .max(1)
}

fn report(
    cop: &TravelAround,
    source: &SourceFile,
    span: (usize, usize),
    replace: String,
    before: String,
    around: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(span.0);
    let mut diag = cop.diagnostic(source, line, col, MSG.into());
    diag.highlight_length = first_line(source, span.0, span.1);
    let inserted = push_replace(
        corrections,
        around.start_byte(),
        around.start_byte(),
        before,
        cop.name(),
    );
    let replaced = push_replace(corrections, span.0, span.1, replace, cop.name());
    if inserted && replaced {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn report_block(
    cop: &TravelAround,
    source: &SourceFile,
    call: Node<'_>,
    block: Node<'_>,
    run: Node<'_>,
    around: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    report(
        cop,
        source,
        (call.start_byte(), block.end_byte()),
        node_text(source, run),
        format!("before {{ {} }}\n\n", send_src(source, call, block)),
        around,
        diagnostics,
        corrections,
    );
}

fn report_pass(
    cop: &TravelAround,
    source: &SourceFile,
    call: Node<'_>,
    lvar: Node<'_>,
    around: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let method = method_node(call)
        .map(|m| node_text(source, m))
        .unwrap_or_default();
    report(
        cop,
        source,
        (call.start_byte(), call.end_byte()),
        format!("{}.run", node_text(source, lvar)),
        format!("before {{ {method} }}\n\n"),
        around,
        diagnostics,
        corrections,
    );
}

impl Cop for TravelAround {
    fn name(&self) -> &'static str {
        "RSpecRails/TravelAround"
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
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        TRAVEL
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if let Some((block, run, around)) = travel_block(source, node) {
            report_block(
                self,
                source,
                node,
                block,
                run,
                around,
                diagnostics,
                &mut corrections,
            );
            return;
        }
        let Some(lvar) = block_pass_lvar(node) else {
            return;
        };
        let Some(around) = surrounding_around(source, node) else {
            return;
        };
        report_pass(
            self,
            source,
            node,
            lvar,
            around,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::correction::CorrectionSet;
    use crate::cop::walker::BatchedWalker;

    crate::cop_fixture_tests!(TravelAround, "cops/rspec_rails/travel_around");

    fn collect_corrs(src: &str) -> Vec<Correction> {
        let source = SourceFile::from_bytes("t_spec.rb", src.as_bytes().to_vec());
        let tree = crate::parse::parse_ruby(&source).expect("parse");
        let mut corrs = Vec::new();
        BatchedWalker::new(vec![&TravelAround], vec![&CopConfig::default()]).walk(
            &source,
            tree.root_node(),
            &mut Vec::new(),
            Some(&mut corrs),
        );
        corrs
    }

    fn corrected(src: &str) -> String {
        let bytes = CorrectionSet::from_vec(collect_corrs(src)).apply(src.as_bytes());
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn autocorrect_matches_rubocop() {
        assert!(TravelAround.supports_autocorrect());
        assert!(!TravelAround.safe_autocorrect());
        assert_eq!(
            corrected("around do |spec|\n  travel_to('2021-06-02 18:25'.in_time_zone) { spec.run }\nend\n"),
            "before { travel_to('2021-06-02 18:25'.in_time_zone) }\n\naround do |spec|\n  spec.run\nend\n"
        );
        assert_eq!(
            corrected("around do |example|\n  freeze_time do\n    example.run\n  end\nend\n"),
            "before { freeze_time }\n\naround do |example|\n  example.run\nend\n"
        );
        assert_eq!(
            corrected("around do |example|\n  freeze_time(&example)\nend\n"),
            "before { freeze_time }\n\naround do |example|\n  example.run\nend\n"
        );
        assert_eq!(
            corrected("around do |example|\n  foo\n\n  freeze_time do\n    example.run\n  end\nend\n"),
            "before { freeze_time }\n\naround do |example|\n  foo\n\n  example.run\nend\n"
        );
        assert_eq!(
            corrected(
                "RSpec.describe Foo do\n  around do |example|\n    freeze_time do\n      example.run\n    end\n  end\nend\n"
            ),
            "RSpec.describe Foo do\n  before { freeze_time }\n\naround do |example|\n    example.run\n  end\nend\n"
        );
    }
}
