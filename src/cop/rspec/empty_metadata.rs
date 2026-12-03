//! RSpec/EmptyMetadata — remove empty metadata hash.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{METADATA_CALLS, RSPEC_INCLUDE};
use crate::cop::rspec::metadata_args;
use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyMetadata;
const MSG: &str = "Avoid empty metadata hash.";

fn strip_left_comma(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    while i > 0 && bytes[i - 1].is_ascii_whitespace() { i -= 1; }
    if i > 0 && bytes[i - 1] == b',' { i -= 1; }
    while i > 0 && bytes[i - 1].is_ascii_whitespace() { i -= 1; }
    i
}

impl Cop for EmptyMetadata {
    fn name(&self) -> &'static str { "RSpec/EmptyMetadata" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn supports_autocorrect(&self) -> bool { true }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(md) = metadata_args::from_call(source, node) else { return; };
        let Some(hash) = md.hash else { return; };
        if hash.named_child_count() > 0 { return; }
        let (line, col) = source.offset_to_line_col(hash.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        if push_replace(
            &mut corrections,
            strip_left_comma(source.as_bytes(), hash.start_byte()),
            hash.end_byte(),
            "",
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
        let _ = METADATA_CALLS;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyMetadata, "cops/rspec/empty_metadata");
}
