//! RSpec/RemoveConst — ban `remove_const` in specs.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RemoveConst;

const MSG: &str =
    "Do not use remove_const in specs. Consider using e.g. `stub_const`.";

fn sym_is_remove_const(source: &SourceFile, arg: Node<'_>) -> bool {
    let b = node_bytes(source, arg);
    matches!(arg.kind(), "simple_symbol" | "symbol")
        && b.strip_prefix(b":").unwrap_or(b) == b"remove_const"
}

fn is_remove_const_call(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(method) = call_method_name(source, node) else {
        return false;
    };
    if method != b"send" && method != b"__send__" {
        return false;
    }
    argument_nodes(node)
        .first()
        .is_some_and(|a| sym_is_remove_const(source, *a))
}

impl Cop for RemoveConst {
    fn name(&self) -> &'static str {
        "RSpec/RemoveConst"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"send", b"__send__"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !is_remove_const_call(source, node) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RemoveConst, "cops/rspec/remove_const");
}
