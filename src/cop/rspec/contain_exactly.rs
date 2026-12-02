//! RSpec/ContainExactly — prefer `match_array` when every arg is a splat.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{argument_nodes, call_method_name, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ContainExactly;

const MSG: &str = "Prefer `match_array` when matching array values.";

fn splat_inners<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<Vec<&'a [u8]>> {
    let args = argument_nodes(node);
    if args.is_empty() {
        return None;
    }
    args.iter()
        .map(|arg| {
            (arg.kind() == "splat_argument")
                .then(|| arg.named_child(0))
                .flatten()
                .map(|inner| node_bytes(source, inner))
        })
        .collect()
}

fn match_array_replacement(inners: &[&[u8]]) -> String {
    format!(
        "match_array({})",
        inners
            .iter()
            .map(|b| String::from_utf8_lossy(b))
            .collect::<Vec<_>>()
            .join(" + ")
    )
}

fn check_call(
    cop: &ContainExactly,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if call_method_name(source, node) != Some(b"contain_exactly") {
        return;
    }
    let Some(inners) = splat_inners(source, node) else {
        return;
    };
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    if push_replace(
        corrections,
        node.start_byte(),
        node.end_byte(),
        match_array_replacement(&inners),
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for ContainExactly {
    fn name(&self) -> &'static str {
        "RSpec/ContainExactly"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"contain_exactly"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_call(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ContainExactly, "cops/rspec/contain_exactly");
}
