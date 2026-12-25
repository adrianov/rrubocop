//! Lint/ToEnumArguments — `to_enum(:method, ...)` must forward every
//! parameter of the enclosing method.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/to_enum_arguments.rb

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

mod params;
mod passes;

use params::def_params;
use passes::{argument_passes, name_arg_matches};

/// Lint/ToEnumArguments.
pub struct ToEnumArguments;

const MSG: &str = "Ensure you correctly provided all the arguments.";

fn check_call(source: &SourceFile, node: Node<'_>) -> Option<()> {
    if !receiver_is_self(source, node) {
        return None;
    }
    let def_node =
        ancestors_of(node).find(|a| matches!(a.kind(), "method" | "singleton_method"))?;
    let args = args_of(node);
    let def_name = def_name_of(source, def_node)?;
    if !name_arg_matches(source, args.first().copied(), &def_name) {
        return None; // wrapped like `T.must(__callee__)` — not checked
    }
    unpassed_def_param(source, def_node, &args[1..]).then_some(())
}

/// `__callee__` style call must sit on `self` (or be receiver-less).
fn receiver_is_self(source: &SourceFile, node: Node<'_>) -> bool {
    !node
        .child_by_field_name("receiver")
        .is_some_and(|r| node_bytes(source, r) != b"self")
}

fn def_name_of(source: &SourceFile, def_node: Node<'_>) -> Option<String> {
    let name = def_node.child_by_field_name("name")?;
    Some(String::from_utf8_lossy(node_bytes(source, name)).into_owned())
}

/// Offense when any declared parameter is not passed as declared.
fn unpassed_def_param(source: &SourceFile, def_node: Node<'_>, send_args: &[Node<'_>]) -> bool {
    let mut index = 0usize;
    for arg in def_params(source, def_node) {
        let (ok, advance) = argument_passes(source, &arg, send_args, index);
        index += advance;
        if !ok {
            return true; // offense
        }
    }
    false
}

fn ancestors_of(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    let mut next = node.parent();
    std::iter::from_fn(move || {
        let cur = next?;
        next = cur.parent();
        Some(cur)
    })
}

fn args_of(node: Node<'_>) -> Vec<Node<'_>> {
    let Some(list) = node.child_by_field_name("arguments") else {
        return Vec::new();
    };
    let mut cur = list.walk();
    list.named_children(&mut cur)
        .filter(|c| !matches!(c.kind(), "," | "comment"))
        .collect()
}

impl Cop for ToEnumArguments {
    fn name(&self) -> &'static str {
        "Lint/ToEnumArguments"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false // Enabled: pending
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to_enum", b"enum_for"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        if check_call(source, node).is_some() {
            let (line, col) = source.offset_to_line_col(node.start_byte());
            diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ToEnumArguments, "cops/lint/to_enum_arguments");
}
