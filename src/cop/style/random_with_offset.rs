//! Style/RandomWithOffset — `rand(6) + 1` → `rand(1..6)`.

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod probe;
mod shapes;

use shapes::{modified_shape, offset_shape};

pub struct RandomWithOffset;

const MSG: &str = "Prefer ranges when generating random numbers instead of integers with offsets.";

impl Cop for RandomWithOffset {
    fn name(&self) -> &'static str {
        "Style/RandomWithOffset"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary", "call", "csend"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"succ", b"pred", b"next"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let shape = match node.kind() {
            "binary" => offset_shape(source, node),
            _ => modified_shape(source, node),
        };
        let Some(shape) = shape else {
            return;
        };
        let msg = MSG.to_string();
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        if let Some(corr) = corrections.as_deref_mut() {
            corr.push(Correction {
                start: node.start_byte(),
                end: node.end_byte(),
                replacement: format!("{}({}..{})", shape.prefix, shape.lo, shape.hi),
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
    crate::cop_fixture_tests!(RandomWithOffset, "cops/style/random_with_offset");
}
