//! Rails/FreezeTime — `freeze_time` over `travel_to(Time.now)`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, is_const_named, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct FreezeTime;

const MSG: &str = "Use `freeze_time` instead of `travel_to`.";
const NOW_METHODS: [&str; 3] = ["now", "new", "current"];
const CONVERT_METHODS: [&str; 2] = ["to_time", "in_time_zone"];

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

/// `::Time`-style scope resolution ending in `Time` / `DateTime`.
fn time_class_scope(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.walk();
    let kids: Vec<Node<'_>> = node.children(&mut cur).collect();
    kids.len() == 2
        && kids[0].kind() == "::"
        && (is_const_named(source, kids[1], b"Time") || is_const_named(source, kids[1], b"DateTime"))
}

/// `Time` / `DateTime` / `::Time` / `::DateTime`.
fn time_class_const(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "constant" => {
            (is_const_named(source, node, b"Time") || is_const_named(source, node, b"DateTime"))
                && node.parent().map(|p| p.kind() != "scope_resolution").unwrap_or(true)
        }
        "scope_resolution" => time_class_scope(source, node),
        _ => false,
    }
}

/// `Time.zone` bare or `::Time.zone`.
fn time_zone_call(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"zone")
        && call_receiver(node)
            .map(|recv| time_class_const(source, recv))
            .unwrap_or(false)
}

fn method_name_str<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    std::str::from_utf8(call_method_name(source, node)?).ok()
}

/// RuboCop's `*node.first_argument&.children` triple: receiver, method, extra arg.
fn call_children<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, &'a str)> {
    let child = call_receiver(node)?;
    let method = method_name_str(source, node)?;
    Some((child, method))
}

fn current_time(source: &SourceFile, child: Node<'_>, method: &str) -> bool {
    if !NOW_METHODS.contains(&method) {
        return false;
    }
    if is_call_kind(child.kind()) {
        return time_zone_call(source, child);
    }
    time_class_const(source, child)
}

fn current_time_with_convert(source: &SourceFile, child: Node<'_>, method: &str) -> bool {
    if !CONVERT_METHODS.contains(&method) || !is_call_kind(child.kind()) {
        return false;
    }
    // A converted time call has no argument of its own.
    if !argument_nodes(child).is_empty() {
        return false;
    }
    let Some((grand, grand_method)) = call_children(source, child) else {
        return false;
    };
    current_time(source, grand, grand_method)
}

fn block_pass_replacement(source: &SourceFile, arg: Node<'_>) -> Option<String> {
    let text = node_text(source, arg);
    if !text.starts_with('&') {
        return None;
    }
    Some(format!("freeze_time({text})"))
}

/// Either recognized "current time" shape.
fn current_time_shape(source: &SourceFile, child: Node<'_>, method: &str) -> bool {
    current_time(source, child, method) || current_time_with_convert(source, child, method)
}

/// `freeze_time` replacement text, carrying over a trailing block-pass arg.
fn freeze_time_replacement(source: &SourceFile, args: &[Node<'_>]) -> String {
    args.last()
        .and_then(|last| block_pass_replacement(source, *last))
        .unwrap_or_else(|| "freeze_time".to_string())
}

/// Whole-call replacement hit for `travel_to` → `freeze_time`.
fn freeze_time_hit(node: Node<'_>, replacement: String) -> Hit {
    Hit::node(node, MSG.to_string()).edit(node.start_byte(), node.end_byte(), replacement)
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit> {
    let args = argument_nodes(node);
    let arg = *args.first()?;
    if !is_call_kind(arg.kind()) {
        return None;
    }
    let Some((child, method)) = call_children(source, arg) else {
        return None;
    };
    if !current_time_shape(source, child, method) {
        return None;
    }
    let replacement = freeze_time_replacement(source, &args);
    Some(freeze_time_hit(node, replacement))
}

impl Cop for FreezeTime {
    fn name(&self) -> &'static str {
        "Rails/FreezeTime"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"travel_to"]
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
    crate::cop_fixture_tests!(FreezeTime, "cops/rails/freeze_time");
}
