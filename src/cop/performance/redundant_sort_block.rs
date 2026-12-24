//! Performance/RedundantSortBlock — `sort` instead of `sort { |a, b| a <=> b }`.

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::sort_cmp::{sort_cmp, sort_range};
use super::util::{emit_opt, Hit};

pub struct RedundantSortBlock;

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let cmp = sort_cmp(source, node).filter(|c| c.ascending)?;
    let (start, end) = sort_range(&cmp)?;
    Some(Hit::new(start, end, "Use `sort` without block.".into()).edit(start, end, "sort"))
}

impl Cop for RedundantSortBlock {
    fn name(&self) -> &'static str {
        "Performance/RedundantSortBlock"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"sort"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantSortBlock, "cops/performance/redundant_sort_block");
}
