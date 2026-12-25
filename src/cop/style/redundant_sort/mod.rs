//! Style/RedundantSort — `sort.first`/`sort_by.last` → `min`/`max`/`min_by`/`max_by`.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_sort.rb

mod accessors;

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, push_replace};
use crate::cop::{Cop, CopConfig, Diagnostic};
use crate::correction::Correction;
use crate::parse::source::SourceFile;

use accessors::{accessor_of, is_call, safe_nav, suggestion, Accessor};

pub struct RedundantSort;

fn msg(suggestion: &str, sorter: &[u8], accessor_source: &str) -> String {
    format!(
        "Use `{}` instead of `{}...{}`.",
        suggestion,
        String::from_utf8_lossy(sorter),
        accessor_source
    )
}

/// `sort` (no args, no block) or `sort_by` (block or `&:sym` argument).
fn sorter_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    if !is_call(node) || safe_nav(node) {
        return None;
    }
    let method = call_method_name(source, node)?;
    sorter_shape(node, method)
}

fn sorter_shape<'a>(node: Node<'a>, method: &'a [u8]) -> Option<&'a [u8]> {
    let has_block = node.child_by_field_name("block").is_some();
    let args = argument_nodes(node);
    match method {
        b"sort" if !has_block && args.is_empty() => Some(method),
        b"sort_by" if has_block || args.iter().any(|a| a.kind() == "block_argument") => {
            Some(method)
        }
        _ => None,
    }
}

struct Detection<'a> {
    accessor: Accessor<'a>,
    sorter_name: &'a [u8],
}

fn detect<'a>(source: &'a SourceFile, sorter: Node<'a>) -> Option<(Detection<'a>, &'static str)> {
    let sorter_name = sorter_call(source, sorter)?;
    let accessor = accessor_over_sorter(source, sorter)?;
    let suggested = suggestion(sorter_name, accessor.arg, accessor.method)?;
    Some((
        Detection {
            accessor,
            sorter_name,
        },
        suggested,
    ))
}

/// The accessor must read exactly the sorter: its receiver is the sorter call.
fn accessor_over_sorter<'a>(source: &'a SourceFile, sorter: Node<'a>) -> Option<Accessor<'a>> {
    let accessor_node = sorter.parent()?;
    let accessor = accessor_of(source, accessor_node)?;
    let receiver = accessor_node
        .child_by_field_name("receiver")
        .or_else(|| accessor_node.child_by_field_name("object"))?;
    if receiver.id() != sorter.id() {
        return None;
    }
    Some(accessor)
}

impl Cop for RedundantSort {
    fn name(&self) -> &'static str {
        "Style/RedundantSort"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"sort", b"sort_by"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((det, suggested)) = detect(source, node) else {
            return;
        };
        let mut diag = self.report(source, node, &det, suggested);
        if let Some(sel) = node.child_by_field_name("method") {
            if self.apply_corrections(&mut corrections, &det, suggested, sel) {
                diag.corrected = true;
            }
        }
        diagnostics.push(diag);
    }
}

impl RedundantSort {
    fn report(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        det: &Detection<'_>,
        suggested: &'static str,
    ) -> Diagnostic {
        let start = sorter_selector_start(node);
        let end = det.accessor.node.end_byte();
        let accessor_source = accessor_text(source, det);
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, msg(suggested, det.sorter_name, &accessor_source));
        diag.highlight_length = end - start;
        diag
    }

    /// Replace `sort`/`sort_by` selector, drop the accessor.
    fn apply_corrections(
        &self,
        corrections: &mut Option<&mut Vec<Correction>>,
        det: &Detection<'_>,
        suggested: &'static str,
        sel: Node<'_>,
    ) -> bool {
        let mut any = push_replace(
            corrections,
            sel.start_byte(),
            sel.end_byte(),
            suggested,
            self.name(),
        );
        any |= push_replace(
            corrections,
            det.accessor.selector_start,
            det.accessor.node.end_byte(),
            "",
            self.name(),
        );
        any
    }
}

fn sorter_selector_start(node: Node<'_>) -> usize {
    node.child_by_field_name("method")
        .map(|m| m.start_byte())
        .unwrap_or(node.start_byte())
}

fn accessor_text(source: &SourceFile, det: &Detection<'_>) -> String {
    String::from_utf8_lossy(
        &source.as_bytes()[det.accessor.selector_start..det.accessor.node.end_byte()],
    )
    .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantSort, "cops/style/redundant_sort");
}
