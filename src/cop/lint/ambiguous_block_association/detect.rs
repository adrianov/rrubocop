//! Brace-block and `do…end` detection for Lint/AmbiguousBlockAssociation.

use tree_sitter::Node;

use super::util::{
    allowed_outer, allowed_param, ambiguous_brace_param, attached_block, is_call, method_name,
    parenthesized, send_without_block,
};
use super::AmbiguousBlockAssociation;
use crate::cop::shared::{argument_nodes, call_method_name, method_node, node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

const BLOCK_METHODS: &[&[u8]] = &[
    b"map",
    b"collect",
    b"flat_map",
    b"collect_concat",
    b"select",
    b"filter",
    b"find_all",
    b"reject",
    b"find",
    b"detect",
    b"each",
    b"each_with_object",
    b"each_with_index",
    b"reduce",
    b"inject",
    b"sort_by",
    b"min_by",
    b"max_by",
    b"group_by",
    b"filter_map",
];

fn wrap_args(
    source: &SourceFile,
    node: Node<'_>,
    last: Node<'_>,
    corrections: &mut Option<&mut Vec<Correction>>,
    cop_name: &'static str,
) -> bool {
    let Some(meth) = method_node(node) else {
        return false;
    };
    let Some(first) = argument_nodes(node).first().copied() else {
        return false;
    };
    let mid = String::from_utf8_lossy(&source.as_bytes()[first.start_byte()..last.end_byte()]);
    push_replace(
        corrections,
        meth.end_byte(),
        last.end_byte(),
        format!("({mid})"),
        cop_name,
    )
}

fn report_brace(
    cop: &AmbiguousBlockAssociation,
    source: &SourceFile,
    node: Node<'_>,
    last: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let param = node_text(source, last);
    let method = send_without_block(source, last);
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!(
            "Parenthesize the param `{param}` to make sure that the block will be associated with the `{method}` method call."
        ),
    );
    diag.highlight_length = node.end_byte() - node.start_byte();
    diag.corrected = wrap_args(source, node, last, corrections, cop.name());
    diagnostics.push(diag);
}

/// Brace-block association: `foo bar { }` → parenthesize the param.
pub(super) fn check_brace(
    cop: &AmbiguousBlockAssociation,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if parenthesized(node, source) {
        return;
    }
    let Some(last) = argument_nodes(node).into_iter().last() else {
        return;
    };
    if !ambiguous_brace_param(source, last) || allowed_outer(source, node, last, config) {
        return;
    }
    report_brace(cop, source, node, last, diagnostics, corrections);
}

fn is_candidate(source: &SourceFile, n: Node<'_>, end_pos: usize) -> bool {
    is_call(n)
        && n.end_byte() == end_pos
        && call_method_name(source, n).is_some_and(|m| BLOCK_METHODS.contains(&m))
        && argument_nodes(n).is_empty()
        && attached_block(n).is_none()
}

fn find_block_method_arg<'a>(source: &'a SourceFile, send: Node<'a>) -> Option<Node<'a>> {
    let args = send.child_by_field_name("arguments")?;
    let end_pos = args.end_byte();
    let last = argument_nodes(send).into_iter().last()?;
    let mut stack = vec![last];
    while let Some(n) = stack.pop() {
        if is_candidate(source, n, end_pos) {
            return Some(n);
        }
        let mut cur = n.walk();
        stack.extend(n.named_children(&mut cur));
    }
    None
}

fn report_do_end(
    cop: &AmbiguousBlockAssociation,
    source: &SourceFile,
    outer: Node<'_>,
    inner: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(inner.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!(
            "`{}` is called without a block because the `do` block binds to `{}`. Use braces or extract to a variable.",
            method_name(source, inner),
            method_name(source, outer)
        ),
    );
    // RuboCop only autocorrects the brace-block path.
    diag.correctable = false;
    diag.highlight_length = inner.end_byte() - inner.start_byte();
    diagnostics.push(diag);
}

/// `do…end` that binds to the outer call instead of an enumerable in the args.
pub(super) fn check_do_end(
    cop: &AmbiguousBlockAssociation,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(block) = attached_block(node).filter(|b| b.kind() == "do_block") else {
        return;
    };
    if block.parent() != Some(node) || parenthesized(node, source) || argument_nodes(node).is_empty()
    {
        return;
    }
    let Some(inner) = find_block_method_arg(source, node) else {
        return;
    };
    if allowed_param(config, source, inner) {
        return;
    }
    report_do_end(cop, source, node, inner, diagnostics);
}
