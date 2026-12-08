//! Rails/ActiveRecordCallbacksOrder — declare callbacks in execution order.

use tree_sitter::Node;

use super::util::{Hit, emit};
use crate::cop::shared::call_method_name;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ActiveRecordCallbacksOrder;

const CALLBACKS: &[&[u8]] = &[
    b"after_initialize",
    b"before_validation",
    b"after_validation",
    b"before_save",
    b"around_save",
    b"before_create",
    b"around_create",
    b"after_create",
    b"before_update",
    b"around_update",
    b"after_update",
    b"before_destroy",
    b"around_destroy",
    b"after_destroy",
    b"after_save",
    b"after_commit",
    b"after_rollback",
    b"after_find",
    b"after_touch",
];

fn callback_index(name: &[u8]) -> Option<usize> {
    CALLBACKS.iter().position(|c| *c == name)
}

fn has_trailing_block(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| matches!(c.kind(), "block" | "do_block"))
}

fn is_callback<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    if !matches!(node.kind(), "call" | "command" | "command_call") {
        return None;
    }
    // RuboCop only counts bare `send` children of the class body — block
    // forms (`before_validation { ... }`) appear as `block` nodes and are skipped.
    if has_trailing_block(node) {
        return None;
    }
    let name = call_method_name(source, node)?;
    callback_index(name).map(|_| name)
}

fn body_children<'a>(class_node: Node<'a>) -> Vec<Node<'a>> {
    let Some(body) = class_node.child_by_field_name("body") else {
        return Vec::new();
    };
    if body.kind() == "body_statement" {
        let mut cur = body.walk();
        return body.named_children(&mut cur).collect();
    }
    vec![body]
}

fn defined_callbacks<'a>(
    source: &'a SourceFile,
    class_node: Node<'a>,
) -> Vec<(Node<'a>, &'a [u8])> {
    body_children(class_node)
        .into_iter()
        .filter_map(|n| is_callback(source, n).map(|name| (n, name)))
        .collect()
}

fn comment_only_line(source: &SourceFile, line: usize) -> bool {
    source
        .line_text(line)
        .is_some_and(|t| matches!(t.trim_start().chars().next(), Some('#')))
}

fn line_end(source: &SourceFile, line: usize) -> usize {
    source
        .line_start(line + 1)
        .unwrap_or_else(|| source.as_bytes().len())
}

/// Byte range covering preceding full-line comments through the callback's line.
fn range_with_comment(source: &SourceFile, node: Node<'_>) -> (usize, usize) {
    let (mut start_line, _) = source.offset_to_line_col(node.start_byte());
    let (end_line, _) =
        source.offset_to_line_col(node.end_byte().saturating_sub(1).max(node.start_byte()));
    while start_line > 1 && comment_only_line(source, start_line - 1) {
        start_line -= 1;
    }
    (
        source.line_start(start_line).unwrap_or(node.start_byte()),
        line_end(source, end_line),
    )
}

fn offense_msg(current: &[u8], previous: &[u8]) -> String {
    let current = std::str::from_utf8(current).unwrap_or("callback");
    let previous = std::str::from_utf8(previous).unwrap_or("callback");
    format!("`{current}` is supposed to appear before `{previous}`.")
}

fn hit_with_move(source: &SourceFile, node: Node<'_>, previous: Node<'_>, msg: String) -> Hit {
    let hit = Hit::node(node, msg);
    let (ps, pe) = range_with_comment(source, previous);
    let (cs, ce) = range_with_comment(source, node);
    if cs < pe {
        return hit;
    }
    let bytes = source.as_bytes();
    let curr = String::from_utf8_lossy(&bytes[cs..ce]).into_owned();
    let prev = String::from_utf8_lossy(&bytes[ps..pe]).into_owned();
    hit.edit(ps, pe, format!("{curr}{prev}")).edit(cs, ce, "")
}

fn report_out_of_order(
    cop: &ActiveRecordCallbacksOrder,
    source: &SourceFile,
    node: Node<'_>,
    name: &[u8],
    previous: Node<'_>,
    previous_name: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    emit(
        cop,
        source,
        hit_with_move(source, node, previous, offense_msg(name, previous_name)),
        diagnostics,
        corrections,
    );
}

fn check_class(
    cop: &ActiveRecordCallbacksOrder,
    source: &SourceFile,
    class_node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let mut previous_index = usize::MAX;
    let mut previous_node: Option<Node<'_>> = None;
    let mut previous_name: &[u8] = b"";
    for (node, name) in defined_callbacks(source, class_node) {
        let index = callback_index(name).unwrap_or(0);
        if let Some(prev) = previous_node.filter(|_| index < previous_index) {
            report_out_of_order(
                cop,
                source,
                node,
                name,
                prev,
                previous_name,
                diagnostics,
                corrections,
            );
        }
        previous_index = index;
        previous_node = Some(node);
        previous_name = name;
    }
}

impl Cop for ActiveRecordCallbacksOrder {
    fn name(&self) -> &'static str {
        "Rails/ActiveRecordCallbacksOrder"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_class(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cop::walker::BatchedWalker;
    use crate::correction::CorrectionSet;

    crate::cop_fixture_tests!(
        ActiveRecordCallbacksOrder,
        "cops/rails/active_record_callbacks_order"
    );

    fn collect_corrs(src: &str) -> Vec<Correction> {
        let source = SourceFile::from_bytes("app/models/user.rb", src.into());
        let tree = crate::parse::parse_ruby(&source).expect("parse");
        let mut corrs = Vec::new();
        BatchedWalker::new(
            vec![&ActiveRecordCallbacksOrder],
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
    fn autocorrect_swaps_out_of_order_pair() {
        let src = "class User < ApplicationRecord\n  after_touch :t\n  after_save :s\nend\n";
        assert_eq!(
            corrected(src),
            "class User < ApplicationRecord\n  after_save :s\n  after_touch :t\nend\n"
        );
    }

    #[test]
    fn autocorrect_moves_with_leading_comments() {
        let src = "class User < ApplicationRecord\n  # touch\n  after_touch :t\n  # save\n  after_save :s\nend\n";
        assert_eq!(
            corrected(src),
            "class User < ApplicationRecord\n  # save\n  after_save :s\n  # touch\n  after_touch :t\nend\n"
        );
    }
}
