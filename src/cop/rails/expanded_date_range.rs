//! Rails/ExpandedDateRange — `date.all_day` over `beginning_of_day..end_of_day`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ExpandedDateRange;

const MSG: &str = "Use `{preferred}` instead.";

const PREFERRED_METHODS: [(&str, &str); 5] = [
    ("beginning_of_day", "all_day"),
    ("beginning_of_week", "all_week"),
    ("beginning_of_month", "all_month"),
    ("beginning_of_quarter", "all_quarter"),
    ("beginning_of_year", "all_year"),
];

fn mapped_end_method(begin_method: &str) -> Option<&'static str> {
    match begin_method {
        "beginning_of_day" => Some("end_of_day"),
        "beginning_of_week" => Some("end_of_week"),
        "beginning_of_month" => Some("end_of_month"),
        "beginning_of_quarter" => Some("end_of_quarter"),
        "beginning_of_year" => Some("end_of_year"),
        _ => None,
    }
}

fn method_str<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    call_method_name(source, node)
        .and_then(|m| std::str::from_utf8(m).ok())
}

/// Receiver source; `None` when the side is not a receiver-carrying call.
fn receiver_source(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if !matches!(node.kind(), "call" | "command" | "command_call") {
        return None;
    }
    let recv = call_receiver(node)?;
    Some(
        std::str::from_utf8(node_bytes(source, recv))
            .ok()?
            .to_string(),
    )
}

fn arg_source(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

fn arguments_of(node: Node<'_>) -> Vec<Node<'_>> {
    node.child_by_field_name("arguments")
        .map(|args| {
            let mut cur = args.walk();
            args.children(&mut cur)
                .filter(|c| c.is_named() && c.kind() != "comment")
                .collect()
        })
        .unwrap_or_default()
}

/// `receiver.<preferred>` base, requiring both sides to share the receiver.
fn shared_receiver_base(
    source: &SourceFile,
    begin: Node<'_>,
    end: Node<'_>,
    preferred: &str,
) -> Option<String> {
    let begin_source = receiver_source(source, begin)?;
    // Both sides must expand the same receiver.
    if begin_source != receiver_source(source, end)? {
        return None;
    }
    Some(format!("{begin_source}.{preferred}"))
}

/// Args tail: reject any leftover args, else the bare `receiver.all_week` base.
fn base_or_reject(
    _source: &SourceFile,
    begin: Node<'_>,
    end: Node<'_>,
    base: String,
) -> Option<String> {
    if !arguments_of(begin).is_empty() || !arguments_of(end).is_empty() {
        return None;
    }
    Some(base)
}

/// Argument text when both sides expand with exactly one, equal argument.
fn same_single_arg(source: &SourceFile, begin: Node<'_>, end: Node<'_>) -> Option<String> {
    let begin_args = arguments_of(begin);
    let end_args = arguments_of(end);
    if begin_args.len() != 1 || end_args.len() != 1 {
        return None;
    }
    let arg = arg_source(source, begin_args[0]);
    (arg == arg_source(source, end_args[0])).then(|| arg)
}

/// Preferred replacement method for a `beginning_of_*` call, if mapped.
fn preferred_method(begin_method: &str) -> Option<&'static str> {
    PREFERRED_METHODS
        .iter()
        .find(|(m, _)| *m == begin_method)
        .map(|(_, p)| *p)
}

/// Final replacement for a validated `beginning_of_week` pair.
fn week_replacement(
    source: &SourceFile,
    begin: Node<'_>,
    end: Node<'_>,
    base: String,
) -> Option<String> {
    match same_single_arg(source, begin, end) {
        Some(arg) => Some(format!("{base}({arg})")),
        None if arguments_of(begin).len() == 1 && arguments_of(end).len() == 1 => None,
        None => base_or_reject(source, begin, end, base),
    }
}

/// The `receiver.all_week` part, plus `(arg)` when both sides share one argument.
fn preferred_replacement(source: &SourceFile, begin: Node<'_>, end: Node<'_>) -> Option<String> {
    let begin_method = method_str(source, begin)?;
    let preferred = preferred_method(begin_method)?;
    if mapped_end_method(begin_method) != method_str(source, end) {
        return None;
    }
    let base = shared_receiver_base(source, begin, end, preferred)?;
    if begin_method != "beginning_of_week" {
        return base_or_reject(source, begin, end, base);
    }
    week_replacement(source, begin, end, base)
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit> {
    let begin = node.child_by_field_name("begin")?;
    let end = node.child_by_field_name("end")?;
    let operator = node_bytes(source, node.child_by_field_name("operator")?);
    // Incompatible exclusive ranges are ignored.
    if operator == b"..." {
        return None;
    }
    let replacement = preferred_replacement(source, begin, end)?;
    let msg = MSG.replace("{preferred}", &replacement);
    Some(
        Hit::node(node, msg)
            .edit(node.start_byte(), node.end_byte(), replacement),
    )
}

impl Cop for ExpandedDateRange {
    fn name(&self) -> &'static str {
        "Rails/ExpandedDateRange"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["range"]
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
    crate::cop_fixture_tests!(ExpandedDateRange, "cops/rails/expanded_date_range");
}
