//! Range-arm classification and edits for SlicingWithRange.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

pub(super) fn is_int(source: &SourceFile, node: Node<'_>, text: &[u8]) -> bool {
    node.kind() == "integer" && node_bytes(source, node) == text
}

fn minus_one(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "unary"
        && node
            .child_by_field_name("operator")
            .is_some_and(|o| node_bytes(source, o) == b"-")
        && node
            .child_by_field_name("operand")
            .is_some_and(|o| is_int(source, o, b"1"))
}

fn nil_node(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "nil" && node_bytes(source, node) == b"nil"
}

/// Which correction the matched range needs (reference matcher order).
pub(super) enum Arm {
    /// `0..-1`, `0..nil`, `0...nil` — the brackets are useless.
    Useless,
    /// `x..-1` / `x..nil` / `x...nil` — prefer endless.
    Endless,
    /// `nil..x` — prefer beginless (Ruby 2.7+).
    Beginless,
}

fn end_absent_or_last(source: &SourceFile, end: Node<'_>) -> bool {
    minus_one(source, end) || nil_node(source, end)
}

fn useless_range(source: &SourceFile, end: Node<'_>, inclusive: bool, begin_zero: bool) -> bool {
    let end_drop = end_absent_or_last(source, end);
    begin_zero && ((inclusive && end_drop) || (!inclusive && nil_node(source, end)))
}

fn endless_range(source: &SourceFile, end: Node<'_>, inclusive: bool, begin_zero: bool) -> bool {
    !begin_zero && end_absent_or_last(source, end) && (inclusive || nil_node(source, end))
}

fn beginless_range(
    source: &SourceFile,
    begin: Node<'_>,
    inclusive: bool,
    ruby_version: f64,
) -> bool {
    ruby_version >= 2.7 && nil_node(source, begin) && inclusive
}

pub(super) fn classify(source: &SourceFile, range: Node<'_>, ruby_version: f64) -> Option<Arm> {
    let begin = range.child_by_field_name("begin")?;
    let end = range.child_by_field_name("end")?;
    // Reference matchers require both operands; the dots live between them.
    let bytes = source.as_bytes();
    let inclusive = bytes[begin.end_byte()..end.start_byte()] == *b"..";
    let begin_zero = is_int(source, begin, b"0");
    if useless_range(source, end, inclusive, begin_zero) {
        return Some(Arm::Useless);
    }
    if endless_range(source, end, inclusive, begin_zero) {
        return Some(Arm::Endless);
    }
    if beginless_range(source, begin, inclusive, ruby_version) {
        return Some(Arm::Beginless);
    }
    None
}

/// Current-side text of the offense: `current = arguments` for the dotted
/// form, the whole bracket span otherwise.
fn current_text<'a>(source: &'a SourceFile, node: Node<'_>, range: Node<'_>, span: &str) -> String {
    if node.kind() == "element_reference" {
        span.to_string()
    } else {
        String::from_utf8_lossy(&source.as_bytes()[range.start_byte()..range.end_byte()])
            .into_owned()
    }
}

fn endless_edit(
    source: &SourceFile,
    node: Node<'_>,
    range_node: Node<'_>,
    span_src: &str,
    dotted_partial: bool,
) -> Option<(String, std::ops::Range<usize>)> {
    if dotted_partial {
        return None;
    }
    let end = range_node.child_by_field_name("end")?;
    // `begin..` — everything up to (not including) the removed operand.
    let bytes = source.as_bytes();
    let raw = String::from_utf8_lossy(&bytes[range_node.start_byte()..end.start_byte()]);
    let current = current_text(source, node, range_node, span_src);
    let in_brackets = node.kind() == "element_reference";
    let prefer = if in_brackets {
        format!("[{raw}]")
    } else {
        raw.into_owned()
    };
    Some((
        format!("Prefer `{prefer}` over `{current}`."),
        end.start_byte()..end.end_byte(),
    ))
}

fn beginless_edit(
    source: &SourceFile,
    node: Node<'_>,
    range_node: Node<'_>,
    span_src: &str,
    dotted_partial: bool,
) -> Option<(String, std::ops::Range<usize>)> {
    if dotted_partial {
        return None;
    }
    let begin = range_node.child_by_field_name("begin")?;
    // `..end` — everything after the removed operand.
    let bytes = source.as_bytes();
    let raw = String::from_utf8_lossy(&bytes[begin.end_byte()..range_node.end_byte()]);
    let current = current_text(source, node, range_node, span_src);
    let removal = begin.start_byte()..begin.end_byte();
    let msg = if node.kind() == "element_reference" {
        format!("Prefer `[{raw}]` over `{current}`.")
    } else {
        format!("Prefer `{raw}` over `{current}`.")
    };
    Some((msg, removal))
}

/// `(message, byte range to remove)`; `None` for dotted-partial endless/beginless.
pub(super) fn arm_edit(
    source: &SourceFile,
    node: Node<'_>,
    range_node: Node<'_>,
    span: (usize, usize),
    span_src: &str,
    arm: Arm,
    dotted_partial: bool,
) -> Option<(String, std::ops::Range<usize>)> {
    match arm {
        Arm::Useless => Some((format!("Remove the useless `{span_src}`."), {
            span.0..span.1
        })),
        Arm::Endless => endless_edit(source, node, range_node, span_src, dotted_partial),
        Arm::Beginless => beginless_edit(source, node, range_node, span_src, dotted_partial),
    }
}
