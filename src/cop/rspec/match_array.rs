//! RSpec/MatchArray — `match_array([…])` → `contain_exactly(…)`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{
    argument_nodes, call_method_name, node_text, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MatchArray;

const MSG: &str = "Prefer `contain_exactly` when matching an array literal.";

fn percent_array(source: &SourceFile, arr: Node<'_>) -> bool {
    arr.start_byte()
        .checked_sub(1)
        .is_some_and(|b| source.as_bytes().get(b) == Some(&b'%'))
}

fn array_items(source: &SourceFile, arr: Node<'_>) -> Option<String> {
    if percent_array(source, arr) {
        return None;
    }
    let mut cur = arr.walk();
    let items: Vec<_> = arr
        .named_children(&mut cur)
        .filter(|n| n.kind() != ",")
        .map(|n| node_text(source, n))
        .collect();
    (!items.is_empty()).then(|| format!("contain_exactly({})", items.join(", ")))
}

fn array_literal_items(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let first = argument_nodes(node).into_iter().next().filter(|a| a.kind() == "array")?;
    array_items(source, first)
}

impl Cop for MatchArray {
    fn name(&self) -> &'static str {
        "RSpec/MatchArray"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"match_array"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if call_method_name(source, node) != Some(b"match_array") {
            return;
        }
        let Some(repl) = array_literal_items(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        if push_replace(
            &mut corrections,
            node.start_byte(),
            node.end_byte(),
            repl,
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::cop_fixture_tests!(MatchArray, "cops/rspec/match_array");

    #[test]
    fn empty_array_no_offense() {
        crate::testutil::assert_cop_no_offenses_full(
            &MatchArray,
            b"expect(x).to match_array([])\n",
        );
    }
}
