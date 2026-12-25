//! Style/FileRead — `File.open(...).read` → `File.read(...)` / `File.binread(...)`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, method_node, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod shapes;

use shapes::{mode_argument, open_call, read_node};

pub struct FileRead;

fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

impl Cop for FileRead {
    fn name(&self) -> &'static str {
        "Style/FileRead"
    }

    fn supports_autocorrect(&self) -> bool {
        true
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
        let Some(read_node) = read_node(source, node) else {
            return;
        };
        let args = argument_nodes(node);
        let Some(filename) = args.first() else {
            return;
        };
        let Some(mode) = mode_argument(source, &args) else {
            return;
        };
        let read_method = if mode.ends_with(b"b") { "binread" } else { "read" };
        let Some(selector) = method_node(node) else {
            return;
        };
        report(
            self,
            source,
            read_node,
            selector,
            *filename,
            read_method,
            corrections,
            diagnostics,
        );
    }
}

/// Diagnostic + `File.read`/`File.binread` replacement for the flagged open.
fn report(
    cop: &FileRead,
    source: &SourceFile,
    read_node: Node<'_>,
    selector: Node<'_>,
    filename: Node<'_>,
    read_method: &str,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let replacement = format!("{read_method}({})", text(source, filename));
    let message = format!("Use `File.{read_method}`.");
    let (line, col) = source.offset_to_line_col(read_node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message);
    if push_replace(
        &mut corrections,
        selector.start_byte(),
        read_node.end_byte(),
        replacement,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FileRead, "cops/style/file_read");
}
