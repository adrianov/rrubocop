//! Style/FileTouch — `File.open(f, 'a') {}` → `FileUtils.touch(f)`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_bytes, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct FileTouch;

const APPEND_MODES: &[&[u8]] = &[b"a", b"a+", b"ab", b"a+b", b"at", b"a+t"];

fn open_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node) != Some(b"open") {
        return None;
    }
    let recv = call_receiver(node)?;
    is_const_named(source, recv, b"File").then_some(recv)
}

fn mode_bytes<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    if node.kind() != "string" {
        return None;
    }
    let bytes = node_bytes(source, node);
    let bytes = bytes.strip_prefix(b"'").unwrap_or(bytes);
    let bytes = bytes.strip_prefix(b"\"").unwrap_or(bytes);
    let bytes = bytes.strip_suffix(b"'").unwrap_or(bytes);
    let bytes = bytes.strip_suffix(b"\"").unwrap_or(bytes);
    APPEND_MODES.iter().any(|m| *m == bytes).then_some(bytes)
}


fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

impl Cop for FileTouch {
    fn name(&self) -> &'static str {
        "Style/FileTouch"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"open"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if open_call(source, node).is_none() {
            return;
        }
        let args = argument_nodes(node);
        let Some(filename) = args.first() else {
            return;
        };
        if args.get(1).and_then(|m| mode_bytes(source, *m)).is_none() {
            return;
        }
        // `File.open(f, 'a') {}` — the block is a field of the call itself.
        let Some(block) = node.child_by_field_name("block") else {
            return;
        };
        if block.child_by_field_name("body").is_some() {
            return;
        }
        let filename_src = text(source, *filename);
        report(self, source, node, filename_src, corrections, diagnostics);
    }
}

/// Diagnostic + `FileUtils.touch(f)` replacement for an append-mode open.
fn report(
    cop: &FileTouch,
    source: &SourceFile,
    node: Node<'_>,
    filename_src: String,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let message = format!(
        "Use `FileUtils.touch({filename_src})` instead of `File.open` in append mode \
         with empty block."
    );
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message);
    if push_replace(
        &mut corrections,
        node.start_byte(),
        node.end_byte(),
        format!("FileUtils.touch({filename_src})"),
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FileTouch, "cops/style/file_touch");
}
