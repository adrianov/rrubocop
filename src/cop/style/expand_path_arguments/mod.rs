//! Style/ExpandPathArguments — expand_path/Pathname argument conventions.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/expand_path_arguments.rb

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod helpers;

use helpers::{
    depth, file_expand_path, parent_path, pathname_new_parent, pathname_parent, strip_quotes,
};

pub struct ExpandPathArguments;

const PATHNAME_MSG: &str = "Use `Pathname(__dir__).expand_path` instead of `Pathname(__FILE__).parent.expand_path`.";
const PATHNAME_NEW_MSG: &str = "Use `Pathname.new(__dir__).expand_path` instead of `Pathname.new(__FILE__).parent.expand_path`.";

impl Cop for ExpandPathArguments {
    fn name(&self) -> &'static str {
        "Style/ExpandPathArguments"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"expand_path"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if let Some((path, dir)) = file_expand_path(source, node) {
            check_expand_path(self, source, node, path, dir, diagnostics, corrections);
        } else if let Some(dir) = pathname_parent(source, node) {
            check_pathname(self, source, node, dir, PATHNAME_MSG, diagnostics, corrections);
        } else if let Some(dir) = pathname_new_parent(source, node) {
            check_pathname(
                self, source, node, dir, PATHNAME_NEW_MSG, diagnostics, corrections,
            );
        }
    }
}

fn check_pathname(
    cop: &ExpandPathArguments,
    source: &SourceFile,
    node: Node<'_>,
    dir: Node<'_>,
    msg: &str,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    if node_bytes(source, dir) != b"__FILE__" {
        return;
    }
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg.to_string());
    diag.highlight_length = node.end_byte() - node.start_byte();
    if let Some(corr) = corrections.as_deref_mut() {
        push_pathname_fix(corr, cop, dir);
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// `__FILE__` → `__dir__`, then drop the `.parent` link.
fn push_pathname_fix(corr: &mut Vec<Correction>, cop: &ExpandPathArguments, dir: Node<'_>) {
    corr.push(Correction {
        start: dir.start_byte(),
        end: dir.end_byte(),
        replacement: "__dir__".into(),
        cop_name: cop.name(),
        cop_index: 0,
    });
    // Remove `.parent`: dot + method selector on the parent call.
    push_parent_call_removal(corr, cop, dir);
}

fn check_expand_path(
    cop: &ExpandPathArguments,
    source: &SourceFile,
    node: Node<'_>,
    path: Node<'_>,
    dir: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    if node_bytes(source, dir) != b"__FILE__" || path.kind() != "string" {
        return;
    }
    let raw = String::from_utf8_lossy(node_bytes(source, path)).into_owned();
    let current = strip_quotes(&raw);
    let msg = expand_path_msg(current);
    // Offense at the selector (`expand_path` identifier).
    let sel = node.child_by_field_name("method").unwrap_or(node);
    report_selector(
        cop,
        source,
        sel,
        &msg,
        current,
        path,
        dir,
        corrections,
        diagnostics,
    );
}

/// Diagnostic + fix anchored on the `expand_path` selector.
fn report_selector(
    cop: &ExpandPathArguments,
    source: &SourceFile,
    sel: Node<'_>,
    msg: &str,
    current: &str,
    path: Node<'_>,
    dir: Node<'_>,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let sel_start = sel.start_byte();
    let (line, col) = source.offset_to_line_col(sel_start);
    let mut diag = cop.diagnostic(source, line, col, msg.to_string());
    diag.highlight_length = sel.end_byte() - sel_start;
    if let Some(corr) = corrections.as_deref_mut() {
        apply_expand_path_fix(corr, cop.name(), current, path, dir);
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// Offense message for `expand_path('<current>', __FILE__)`.
fn expand_path_msg(current: &str) -> String {
    let (new_path, new_default) = rewrite_parts(current);
    format!(
        "Use `expand_path({new_path}{new_default})` instead of `expand_path('{current}', __FILE__)`."
    )
}

/// Rewritten first argument and default-dir name for the offense message.
fn rewrite_parts(current: &str) -> (String, &'static str) {
    let parent = parent_path(current);
    let new_path = if parent.is_empty() {
        String::new()
    } else {
        format!("'{parent}', ")
    };
    let new_default = if depth(current) == 0 { "__FILE__" } else { "__dir__" };
    (new_path, new_default)
}

fn apply_expand_path_fix(
    corr: &mut Vec<Correction>,
    cop_name: &'static str,
    current: &str,
    path: Node<'_>,
    dir: Node<'_>,
) {
    let Some(args) = path.parent() else {
        return;
    };
    match depth(current) {
        0 | 1 => {
            let Some((first, last)) = arg_span(args) else {
                return;
            };
            let replacement = if depth(current) == 0 { "__FILE__" } else { "__dir__" };
            corr.push(Correction {
                start: first.start_byte(),
                end: last.end_byte(),
                replacement: replacement.into(),
                cop_name,
                cop_index: 0,
            });
        }
        _ => replace_default_dir(corr, cop_name, current, path, dir),
    }
}

/// (first, last) named children of the expand_path argument list.
fn arg_span(args: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    let mut cur = args.walk();
    let named: Vec<_> = args.named_children(&mut cur).collect();
    named.first().zip(named.last()).map(|(f, l)| (*f, *l))
}

fn replace_default_dir(
    corr: &mut Vec<Correction>,
    cop_name: &'static str,
    current: &str,
    path: Node<'_>,
    dir: Node<'_>,
) {
    let new_path = format!("'{}'", parent_path(current));
    corr.push(Correction {
        start: path.start_byte(),
        end: path.end_byte(),
        replacement: new_path,
        cop_name,
        cop_index: 0,
    });
    corr.push(Correction {
        start: dir.start_byte(),
        end: dir.end_byte(),
        replacement: "__dir__".into(),
        cop_name,
        cop_index: 0,
    });
}

/// Remove `.parent`: dot + method selector on the parent call.
fn push_parent_call_removal(
    corr: &mut Vec<Correction>,
    cop: &ExpandPathArguments,
    dir: Node<'_>,
) {
    let Some(parent_call) = dir.parent().and_then(|p| p.parent()) else {
        return;
    };
    for field in ["operator", "method"] {
        if let Some(part) = parent_call.child_by_field_name(field) {
            corr.push(Correction {
                start: part.start_byte(),
                end: part.end_byte(),
                replacement: String::new(),
                cop_name: cop.name(),
                cop_index: 0,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ExpandPathArguments, "cops/style/expand_path_arguments");
}
