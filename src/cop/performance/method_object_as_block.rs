//! Performance/MethodObjectAsBlock — explicit block instead of `&method(:foo)`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, named_kids};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MethodObjectAsBlock;

fn method_object(source: &SourceFile, node: Node<'_>) -> bool {
    let inner = if node.kind() == "block_argument" {
        named_kids(node).into_iter().next()
    } else {
        Some(node)
    };
    let Some(call) = inner.filter(|n| matches!(n.kind(), "call" | "command")) else {
        return false;
    };
    if call_method_name(source, call) != Some(b"method") {
        return false;
    }
    matches!(argument_nodes(call).as_slice(), [a] if matches!(a.kind(), "simple_symbol" | "delimited_symbol"))
}

impl Cop for MethodObjectAsBlock {
    fn name(&self) -> &'static str {
        "Performance/MethodObjectAsBlock"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block_argument"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        if !method_object(source, node) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            "Use block explicitly instead of block-passing a method object.".into(),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        MethodObjectAsBlock,
        "cops/performance/method_object_as_block"
    );
}
