//! Lint/NonAtomicFileOperation — replace check-then-act file ops.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/non_atomic_file_operation.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, is_const_named, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/NonAtomicFileOperation.
pub struct NonAtomicFileOperation;

const MSG_REMOVE: &str = "Remove unnecessary existence check `{receiver}.{method}`.";
const MSG_CHANGE: &str = "Use atomic file operation method `FileUtils.{method}`.";

use self::corrections::{
    apply_correction, condition_end, const_display, force_method, force_option, keyword_start,
    replacement_method,
};

mod corrections;

const EXIST_RECEIVERS: &[&[u8]] = &[b"FileTest", b"File", b"Dir", b"Shell"];
const IF_PARENT_KINDS: &[&str] = &[
    "if",
    "unless",
    "elsif",
    "if_modifier",
    "unless_modifier",
];

const RESTRICTED_METHODS: &[&str] = &[
    "mkdir",
    "makedirs",
    "mkdir_p",
    "mkpath",
    "remove",
    "delete",
    "unlink",
    "remove_file",
    "rm",
    "rmdir",
    "safe_unlink",
    "remove_dir",
    "remove_entry",
    "remove_entry_secure",
    "rm_f",
    "rm_rf",
];


fn is_exist_call(source: &SourceFile, node: Node<'_>) -> bool {
    if !matches!(node.kind(), "call" | "command" | "command_call") {
        return false;
    }
    let Some(meth) = call_method_name(source, node) else {
        return false;
    };
    if meth != b"exist?" && meth != b"exists?" {
        return false;
    }
    node.child_by_field_name("receiver")
        .is_some_and(|r| EXIST_RECEIVERS.iter().any(|n| is_const_named(source, r, n)))
}

/// Nearest enclosing conditional (`if`/`unless`/…), passing through `then`
/// body wrappers. An `else` branch is an allowed context, not a conditional.
fn enclosing_conditional(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node;
    loop {
        let parent = cur.parent()?;
        if parent.kind() == "then" {
            cur = parent;
            continue;
        }
        return IF_PARENT_KINDS.contains(&parent.kind()).then_some(parent);
    }
}

fn find_exist_node<'a>(source: &'a SourceFile, root: Node<'a>) -> Option<Node<'a>> {
    if is_exist_call(source, root) {
        return Some(root);
    }
    let mut cur = root.walk();
    root.children(&mut cur).find_map(|c| find_exist_node(source, c))
}

fn condition_is_operator_keyword(source: &SourceFile, parent: Node<'_>) -> bool {
    let Some(cond) = parent.child_by_field_name("condition") else {
        return false;
    };
    if cond.kind() != "binary" {
        return false;
    }
    let mut cur = cond.walk();
    cond.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| matches!(node_bytes(source, c), b"&&" | b"||" | b"and" | b"or"))
        .unwrap_or(false)
}

fn allowable_use_with_if(source: &SourceFile, parent: Node<'_>) -> bool {
    if parent.kind() == "conditional" {
        return true;
    }
    let mut cur = parent.walk();
    if parent.children(&mut cur).any(|c| c.kind() == "else") {
        return true;
    }
    condition_is_operator_keyword(source, parent)
}

/// `force: true` / `force: false` pair anywhere in the subtree.

fn register_offense(
    cop: &NonAtomicFileOperation,
    source: &SourceFile,
    node: Node<'_>,
    parent: Node<'_>,
    exist_node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    push_method_change(cop, source, node, diagnostics);
    let start = keyword_start(source, parent);
    let end = condition_end(parent);
    // The "Remove unnecessary existence check" offense spans the `exist?`
    // call itself; the removal range covers the keyword + condition.
    let (line, col) = source.offset_to_line_col(exist_node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, remove_message(source, exist_node));
    if parent.kind() != "elsif"
        && apply_correction(cop.name(), source, node, parent, start, end, &mut corrections)
    {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// Restricted file class + one of the non-atomic operation methods.
fn restricted_file_op(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(method) = call_method_name(source, node) else {
        return false;
    };
    if !RESTRICTED_METHODS.contains(&String::from_utf8_lossy(method).as_ref()) {
        return false;
    }
    node.child_by_field_name("receiver")
        .is_some_and(|receiver| matches!(receiver.kind(), "constant" | "scope_resolution"))
}

/// RuboCop compares the `(arg _)` nodes of both calls by source text.
fn args_match(source: &SourceFile, node: Node<'_>, exist_node: Node<'_>) -> bool {
    let (op_arg, exist_arg) = (
        argument_nodes(node).first().copied(),
        argument_nodes(exist_node).first().copied(),
    );
    match (op_arg, exist_arg) {
        (Some(a), Some(b)) => node_bytes(source, a) == node_bytes(source, b),
        _ => false,
    }
}

/// Restricted file class + one of the non-atomic operation methods.
fn push_method_change(
    cop: &NonAtomicFileOperation,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if force_method(source, node) {
        return;
    }
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let message = MSG_CHANGE.replace(
        "{method}",
        &replacement_method(call_method_name(source, node).unwrap_or(b"")),
    );
    diagnostics.push(cop.diagnostic(source, line, col, message));
}

fn remove_message(source: &SourceFile, exist_node: Node<'_>) -> String {
    let (receiver, method) = (
        exist_node.child_by_field_name("receiver"),
        call_method_name(source, exist_node).unwrap_or(b"exist?"),
    );
    MSG_REMOVE
        .replace(
            "{receiver}",
            &receiver
                .map(|r| const_display(source, r))
                .unwrap_or_default(),
        )
        .replace("{method}", &String::from_utf8_lossy(method))
}


impl Cop for NonAtomicFileOperation {
    fn name(&self) -> &'static str {
        "Lint/NonAtomicFileOperation"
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
        &[
            b"mkdir",
            b"makedirs",
            b"mkdir_p",
            b"mkpath",
            b"remove",
            b"delete",
            b"unlink",
            b"remove_file",
            b"rm",
            b"rmdir",
            b"safe_unlink",
            b"remove_dir",
            b"remove_entry",
            b"remove_entry_secure",
            b"rm_f",
            b"rm_rf",
        ]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if !restricted_file_op(source, node) {
            return;
        }
        // Body statements sit inside a `then` wrapper node; climb to the
        // enclosing conditional.
        let Some(parent) = enclosing_conditional(node) else {
            return;
        };
        if allowable_use_with_if(source, parent) {
            return;
        }
        if force_option(source, node, false) {
            return;
        }
        let Some(exist_node) = find_exist_node(source, parent) else {
            return;
        };
        if !args_match(source, node, exist_node) {
            return;
        }
        register_offense(
            self,
            source,
            node,
            parent,
            exist_node,
            diagnostics,
            corrections,
        );
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NonAtomicFileOperation, "cops/lint/non_atomic_file_operation");
}

