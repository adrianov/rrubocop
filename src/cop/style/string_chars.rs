//! Style/StringChars — `str.chars` instead of `split(//)` / `split('')`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct StringChars;

const BAD_ARGUMENTS: [&[u8]; 3] = [b"//", b"''", b"\"\""];

fn bad_argument(source: &SourceFile, args: &[Node<'_>]) -> bool {
    match args {
        [arg] => {
            let text = node_bytes(source, *arg);
            BAD_ARGUMENTS.iter().any(|bad| *bad == text)
        }
        _ => false,
    }
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, &'a [u8])> {
    if call_method_name(source, node)? != b"split" || !bad_argument(source, &argument_nodes(node)) {
        return None;
    }
    let selector = node.child_by_field_name("method")?;
    Some((
        selector,
        &source.as_bytes()[selector.start_byte()..node.end_byte()],
    ))
}

impl Cop for StringChars {
    fn name(&self) -> &'static str {
        "Style/StringChars"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"split"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((selector, range_src)) = offense(source, node) else {
            return;
        };
        let sel_start = selector.start_byte();
        let node_end = node.end_byte();
        let msg = format!(
            "Use `chars` instead of `{}`.",
            String::from_utf8_lossy(range_src)
        );
        let (line, col) = source.offset_to_line_col(sel_start);
        let mut diag = self.diagnostic(source, line, col, msg);
        diag.highlight_length = node_end - sel_start;
        if let Some(corr) = corrections.as_deref_mut() {
            corr.push(Correction {
                start: sel_start,
                end: node_end,
                replacement: "chars".into(),
                cop_name: self.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(StringChars, "cops/style/string_chars");
}
