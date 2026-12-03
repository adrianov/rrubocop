//! Style/RedundantCurrentDirectoryInPath — drop `./` in `require_relative`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantCurrentDirectoryInPath;

const MSG: &str = "Remove the redundant current directory path.";

fn string_inner<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    if node.kind() != "string" {
        return None;
    }
    let raw = node_bytes(source, node);
    (raw.len() >= 2).then_some(&raw[1..raw.len() - 1])
}

fn prefix_len(content: &[u8]) -> Option<usize> {
    if !content.starts_with(b"./") {
        return None;
    }
    let mut i = 0;
    while i + 1 < content.len() && content[i] == b'.' && content[i + 1] == b'/' {
        i += 2;
        while i < content.len() && content[i] == b'/' {
            i += 1;
        }
    }
    (i > 0).then_some(i)
}

fn offense_range(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize)> {
    if call_method_name(source, node) != Some(b"require_relative") {
        return None;
    }
    let arg = argument_nodes(node).first().copied()?;
    let len = prefix_len(string_inner(source, arg)?)?;
    let start = arg.start_byte() + 1;
    Some((start, start + len))
}

impl Cop for RedundantCurrentDirectoryInPath {
    fn name(&self) -> &'static str {
        "Style/RedundantCurrentDirectoryInPath"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"require_relative"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((start, end)) = offense_range(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if push_replace(&mut corrections, start, end, "", self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RedundantCurrentDirectoryInPath,
        "cops/style/redundant_current_directory_in_path"
    );
}
