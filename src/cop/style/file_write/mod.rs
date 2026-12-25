//! Style/FileWrite — `File.open(f, 'w').write(c)` → `File.write(f, c)`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, method_node, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod shapes;

use shapes::{block_write, body_statements, mode_bytes, open_call, parent_write};

pub struct FileWrite;

fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

/// Heredoc body span of a string node (`<<~TAG` … `TAG`).
fn heredoc_span(node: Node<'_>) -> Option<(usize, usize)> {
    let mut cur = node.walk();
    let body = node.children(&mut cur).find(|c| c.kind() == "heredoc_body")?;
    let mut cur = node.walk();
    let end = node.children(&mut cur).find(|c| c.kind() == "heredoc_end")?;
    Some((body.start_byte(), end.end_byte()))
}

impl Cop for FileWrite {
    fn name(&self) -> &'static str {
        "Style/FileWrite"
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
        let args = argument_nodes(node);
        let Some(filename) = args.first() else {
            return;
        };
        let Some(mode) = args.get(1).and_then(|m| mode_bytes(source, *m)) else {
            return;
        };
        let write_method = if mode.ends_with(b"b") { "binwrite" } else { "write" };
        // Write form: `.write(content)` parent call or `{|f| f.write(c)}` block field.
        let Some((write_node, content)) = write_form(source, node) else {
            return;
        };
        let Some(selector) = method_node(node) else {
            return;
        };
        report(
            self,
            source,
            node,
            write_node,
            selector,
            *filename,
            content,
            write_method,
            corrections,
            diagnostics,
        );
    }
}

/// (offense node, content node) for either supported write form.
fn write_form<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let parent = node.parent()?;
    if let Some(content) = parent_write(source, parent) {
        return Some((parent, content));
    }
    let block = node.child_by_field_name("block")?;
    let (_, content) = block_write(source, block)?;
    Some((node, content))
}

/// Diagnostic + `File.write`/`File.binwrite` replacement for the flagged open.
fn report(
    cop: &FileWrite,
    source: &SourceFile,
    node: Node<'_>,
    write_node: Node<'_>,
    selector: Node<'_>,
    filename: Node<'_>,
    content: Node<'_>,
    write_method: &str,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut replacement =
        format!("{write_method}({}, {})", text(source, filename), text(source, content));
    // Heredoc bodies live outside the call parentheses; re-append them.
    append_heredoc_body(source, node, &mut replacement);
    let message = format!("Use `File.{write_method}`.");
    let (line, col) = source.offset_to_line_col(write_node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message);
    if push_replace(
        &mut corrections,
        selector.start_byte(),
        write_node.end_byte(),
        replacement,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// Re-append the heredoc body of the written string, when present.
fn append_heredoc_body(source: &SourceFile, node: Node<'_>, replacement: &mut String) {
    let Some(block) = node.child_by_field_name("block") else {
        return;
    };
    let Some(body_call) = body_statements(block).first().copied() else {
        return;
    };
    let Some(first) = argument_nodes(body_call).first().copied() else {
        return;
    };
    if first.kind() != "string" {
        return;
    }
    if let Some((start, end)) = heredoc_span(first) {
        let heredoc = String::from_utf8_lossy(&source.as_bytes()[start..end]);
        replacement.push('\n');
        replacement.push_str(&heredoc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FileWrite, "cops/style/file_write");
}
