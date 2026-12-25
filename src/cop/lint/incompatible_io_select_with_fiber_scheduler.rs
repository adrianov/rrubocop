//! Lint/IncompatibleIoSelectWithFiberScheduler — `IO.select` vs Fiber Scheduler.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/incompatible_io_select_with_fiber_scheduler.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, is_const_named, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/IncompatibleIoSelectWithFiberScheduler.
pub struct IncompatibleIoSelectWithFiberScheduler;

fn array_elements(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).collect()
}

fn is_empty_array(node: Option<Node<'_>>) -> bool {
    match node {
        None => true,
        Some(n) if n.kind() == "array" => array_elements(n).is_empty(),
        Some(n) => n.kind() == "nil",
    }
}

fn single_io_array(node: Option<Node<'_>>) -> Option<Node<'_>> {
    let n = node?;
    if n.kind() != "array" {
        return None;
    }
    let elements = array_elements(n);
    if elements.len() == 1 {
        Some(elements[0])
    } else {
        None
    }
}

fn node_source(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

fn preferred(source: &SourceFile, io: Node<'_>, wait: &str, timeout: Option<Node<'_>>) -> String {
    let suffix = timeout
        .map(|t| format!("({})", node_source(source, t)))
        .unwrap_or_default();
    format!("{}.wait_{}{}", node_source(source, io), wait, suffix)
}

fn assignment_form(parent: Option<Node<'_>>) -> bool {
    parent.is_some_and(|p| {
        matches!(
            p.kind(),
            "assignment"
                | "operator_assignment"
                | "left_assignment_list"
                | "multiple_assignment"
                | "destructured_left_assignment"
        )
    })
}

fn report(
    cop: &IncompatibleIoSelectWithFiberScheduler,
    source: &SourceFile,
    node: Node<'_>,
    replacement: String,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let message = format!(
        "Use `{replacement}` instead of `{}`.",
        node_source(source, node)
    );
    let mut diag = cop.diagnostic(source, line, col, message);
    if !assignment_form(node.parent())
        && push_replace(
            &mut corrections,
            node.start_byte(),
            node.end_byte(),
            replacement,
            cop.name(),
        )
    {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for IncompatibleIoSelectWithFiberScheduler {
    fn name(&self) -> &'static str {
        "Lint/IncompatibleIoSelectWithFiberScheduler"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false // Enabled: pending
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false // SafeAutoCorrect: false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"select"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(args) = io_select_args(source, node) else {
            return;
        };
        let read = args.first().copied();
        let write = args.get(1).copied();
        if nonempty_excepts(args.get(2).copied()) {
            return;
        }
        let Some((io, wait)) = single_side_target(read, write) else {
            return;
        };
        let replacement = preferred(source, io, wait, args.get(3).copied());
        report(self, source, node, replacement, diagnostics, corrections);
    }
}

/// `IO.select(...)` shape gate: `select` called on the `IO` constant.
fn io_select_args<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Vec<Node<'a>>> {
    if call_method_name(source, node) != Some(b"select".as_slice()) {
        return None;
    }
    let receiver = node.child_by_field_name("receiver")?;
    if !is_const_named(source, receiver, b"IO") {
        return None;
    }
    Some(argument_nodes(node))
}

/// A non-empty `excepts` array is out of the cop's scope.
fn nonempty_excepts(excepts: Option<Node<'_>>) -> bool {
    excepts.is_some_and(|e| e.kind() == "array" && !array_elements(e).is_empty())
}

/// `IO.select([io], …)` or `IO.select(…, [io], …)` with the other side
/// empty or absent — `(io, wait_kind)` of the single populated side.
fn single_side_target<'a>(
    read: Option<Node<'a>>,
    write: Option<Node<'a>>,
) -> Option<(Node<'a>, &'static str)> {
    let read_io = single_io_array(read).filter(|_| is_empty_array(write));
    let write_io = single_io_array(write).filter(|_| is_empty_array(read));
    if read_io.is_some() {
        read_io.map(|io| (io, "readable"))
    } else {
        write_io.map(|io| (io, "writable"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        IncompatibleIoSelectWithFiberScheduler,
        "cops/lint/incompatible_io_select_with_fiber_scheduler"
    );
}
