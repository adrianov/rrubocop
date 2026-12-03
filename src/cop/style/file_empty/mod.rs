//! Style/FileEmpty — prefer `File.empty?` / `FileTest.empty?`.

mod cmp;
mod helpers;

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;
use helpers::{hit_read_empty, hit_size_zero, hit_zero, message, replacement, Hit};

pub struct FileEmpty;

fn detect(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    match node.kind() {
        "call" | "command" | "command_call" => hit_zero(source, node)
            .or_else(|| hit_size_zero(source, node))
            .or_else(|| hit_read_empty(source, node)),
        "binary" => cmp::hit_size_cmp(source, node).or_else(|| cmp::hit_read_cmp(source, node)),
        _ => None,
    }
}

impl Cop for FileEmpty {
    fn name(&self) -> &'static str {
        "Style/FileEmpty"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call", "binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(hit) = detect(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(hit.start);
        let mut diag = self.diagnostic(source, line, col, message(&hit));
        if push_replace(
            &mut corrections,
            hit.start,
            hit.end,
            replacement(&hit),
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
    crate::cop_fixture_tests!(FileEmpty, "cops/style/file_empty");
}
