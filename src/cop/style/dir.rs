//! Style/Dir — use `__dir__` instead of File expand_path/dirname constructs.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/dir.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct Dir;

const MSG: &str = "Use `__dir__` to get an absolute path to the current file's directory.";

fn is_const_file(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "constant" => node_bytes(source, node) == b"File",
        "scope_resolution" => node
            .child_by_field_name("name")
            .is_some_and(|n| node_bytes(source, n) == b"File"),
        _ => false,
    }
}

fn is_file_keyword(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "identifier" && node_bytes(source, node) == b"__FILE__"
}

fn file_method_call<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    method: &[u8],
) -> Option<Node<'a>> {
    if call_method_name(source, node)? != method || !call_receiver(node).is_some_and(|r| is_const_file(source, r)) {
        return None;
    }
    let args = argument_nodes(node);
    (args.len() == 1).then_some(node)
}

fn file_keyword_arg(source: &SourceFile, node: Node<'_>) -> bool {
    let args = argument_nodes(node);
    args.len() == 1 && is_file_keyword(source, args[0])
}

fn dir_replacement<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if !call_receiver(node).is_some_and(|r| is_const_file(source, r)) {
        return None;
    }
    let inner = argument_nodes(node).into_iter().next()?;
    let method = call_method_name(source, node)?;
    match method {
        b"expand_path" if file_method_with_file_keyword(source, inner, b"dirname") => Some(node),
        b"dirname" if file_method_with_file_keyword(source, inner, b"realpath") => Some(node),
        _ => None,
    }
}

/// `File.<inner_method>(File.<outer>(__FILE__))` chain check.
fn file_method_with_file_keyword(
    source: &SourceFile,
    inner: Node<'_>,
    outer_method: &[u8],
) -> bool {
    file_method_call(source, inner, outer_method)
        .is_some_and(|outer| file_keyword_arg(source, outer))
}

impl Cop for Dir {
    fn name(&self) -> &'static str {
        "Style/Dir"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"expand_path", b"dirname"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if dir_replacement(source, node).is_none() {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        diag.highlight_length = node_bytes(source, node).len();
        if push_replace(
            &mut corrections,
            node.start_byte(),
            node.end_byte(),
            "__dir__",
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Dir, "cops/style/dir");
}
