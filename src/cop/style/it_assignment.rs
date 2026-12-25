//! Style/ItAssignment — assignment to the `it` block parameter (Ruby 3.4).

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ItAssignment;

const MSG: &str = "`it` is the default block parameter; consider another name.";

const BLOCK_KINDS: &[&str] = &["block", "do_block", "lambda"];

fn inside_block(node: Node<'_>) -> bool {
    let mut cur = node.parent();
    while let Some(parent) = cur {
        if BLOCK_KINDS.contains(&parent.kind()) {
            return true;
        }
        cur = parent.parent();
    }
    false
}

/// Assignment-left `it` node, if this assignment targets plain `it`.
fn assigned_it<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let left = node.child_by_field_name("left")?;
    let name = match left.kind() {
        "identifier" => left,
        // `it += 5` nests the assignment target one level down.
        "assignment" => left.child_by_field_name("left")?,
        _ => return None,
    };
    (node_bytes(source, name) == b"it").then_some(name)
}

impl Cop for ItAssignment {
    fn name(&self) -> &'static str {
        "Style/ItAssignment"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment", "operator_assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(name) = assigned_it(source, node) else {
            return;
        };
        if !inside_block(name) {
            return;
        }
        let line = name.start_position().row + 1;
        let mut diag =
            self.diagnostic(source, line, name.start_position().column, MSG.to_string());
        diag.highlight_length = node_bytes(source, name).len();
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ItAssignment, "cops/style/it_assignment");
}
