//! RSpec/VoidExpect — `expect(...)` must chain `.to` / `.not_to`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, inside_example, is_runner};
use crate::cop::shared::{call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct VoidExpect;

const MSG: &str =
    "Do not use `expect()` without `.to` or `.not_to`. Chain the methods or remove it.";

fn parent_is_runner(source: &SourceFile, node: Node<'_>) -> bool {
    node.parent().is_some_and(|p| {
        matches!(p.kind(), "call" | "command")
            && call_method_name(source, p).is_some_and(is_runner)
            && call_receiver(p).is_some_and(|r| r.id() == node.id())
    })
}

impl Cop for VoidExpect {
    fn name(&self) -> &'static str {
        "RSpec/VoidExpect"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"expect"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if call_method_name(source, node) != Some(b"expect") || call_receiver(node).is_some() {
            return;
        }
        if !inside_example(source, node) {
            return;
        }
        if parent_is_runner(source, node) {
            return;
        }
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(VoidExpect, "cops/rspec/void_expect");
}
