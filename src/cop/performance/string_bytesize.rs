//! Performance/StringBytesize — `bytesize` instead of `bytes.size`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{emit_opt, Hit};

pub struct StringBytesize;

fn bytes_call<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    size_call(source, node)?;
    let recv = call_receiver(node)?;
    bytes_receiver(source, recv)
}

fn size_call(source: &SourceFile, node: Node<'_>) -> Option<()> {
    matches!(
        call_method_name(source, node),
        Some(b"size" | b"length" | b"count")
    )
    .then_some(())?;
    argument_nodes(node).is_empty().then_some(())
}

fn bytes_receiver<'a>(source: &SourceFile, recv: Node<'a>) -> Option<Node<'a>> {
    (call_method_name(source, recv) == Some(b"bytes") && argument_nodes(recv).is_empty())
        .then_some(())?;
    let inner = call_receiver(recv)?;
    (inner.kind() != "integer").then_some(recv)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let recv = bytes_call(source, node)?;
    let start = method_node(recv)?.start_byte();
    Some(
        Hit::new(
            start,
            node.end_byte(),
            "Use `String#bytesize` instead of calculating the size of the bytes array.".into(),
        )
        .edit(start, node.end_byte(), "bytesize"),
    )
}

impl Cop for StringBytesize {
    fn name(&self) -> &'static str {
        "Performance/StringBytesize"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"size", b"length", b"count"]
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
    crate::cop_fixture_tests!(StringBytesize, "cops/performance/string_bytesize");
}
