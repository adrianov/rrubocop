//! Performance/Size — `Array`/`Hash` use `size` instead of bare `count`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, is_const_named, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct Size;

fn is_bare_array(source: &SourceFile, node: Node<'_>) -> bool {
    match call_method_name(source, node) {
        Some(b"Array") => call_receiver(node).is_none(),
        Some(b"[]") => call_receiver(node).is_some_and(|r| is_const_named(source, r, b"Array")),
        _ => false,
    }
}

fn is_bare_hash(source: &SourceFile, node: Node<'_>) -> bool {
    match call_method_name(source, node) {
        Some(b"Hash") => call_receiver(node).is_none(),
        Some(b"[]") => call_receiver(node).is_some_and(|r| is_const_named(source, r, b"Hash")),
        _ => false,
    }
}

fn count_receiver(source: &SourceFile, recv: Node<'_>) -> bool {
    match recv.kind() {
        "array" => true,
        "hash" | "bare_hash" => true,
        "call" | "command" => {
            matches!(call_method_name(source, recv), Some(b"to_a" | b"to_h"))
                || is_bare_array(source, recv)
                || is_bare_hash(source, recv)
        }
        _ => false,
    }
}

fn has_block(node: Node<'_>) -> bool {
    node.child_by_field_name("block").is_some()
        || node
            .parent()
            .is_some_and(|p| matches!(p.kind(), "block" | "do_block"))
}

/// A blockless `count` call on a receiver known to be an Array or Hash.
fn bare_count(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"count")
        && !has_block(node)
        && call_receiver(node).is_some_and(|r| count_receiver(source, r))
}

fn method_name_node(node: Node<'_>) -> Node<'_> {
    node.child_by_field_name("method")
        .or_else(|| node.child_by_field_name("name"))
        .unwrap_or(node)
}

impl Cop for Size {
    fn name(&self) -> &'static str {
        "Performance/Size"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"count"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !bare_count(source, node) {
            return;
        }
        let meth = method_name_node(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        let mut diag =
            self.diagnostic(source, line, col, "Use `size` instead of `count`.".to_string());
        diag.corrected = push_replace(
            &mut corrections,
            meth.start_byte(),
            meth.end_byte(),
            "size",
            self.name(),
        );
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Size, "cops/performance/size");
}
