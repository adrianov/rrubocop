//! Performance/SortReverse — `sort.reverse` instead of `sort { |a, b| b <=> a }`.

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::sort_cmp::{sort_cmp, sort_range};
use super::util::{dot, emit_opt, Hit};

pub struct SortReverse;

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let cmp = sort_cmp(source, node).filter(|c| !c.ascending)?;
    let (start, end) = sort_range(&cmp)?;
    let prefer = format!("sort{}reverse", dot(source, node));
    let msg = format!("Use `{prefer}` instead.");
    Some(Hit::new(start, end, msg).edit(start, end, prefer))
}

impl Cop for SortReverse {
    fn name(&self) -> &'static str {
        "Performance/SortReverse"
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
    crate::cop_fixture_tests!(SortReverse, "cops/performance/sort_reverse");
}
