//! RSpec/MessageChain — avoid `receive_message_chain` / `stub_chain`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{call_method_name, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MessageChain;

const METHODS: &[&[u8]] = &[b"receive_message_chain", b"stub_chain"];

impl Cop for MessageChain {
    fn name(&self) -> &'static str {
        "RSpec/MessageChain"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        METHODS
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(method) = call_method_name(source, node) else {
            return;
        };
        if !METHODS.contains(&method) {
            return;
        }
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        let name = std::str::from_utf8(method).unwrap_or("receive_message_chain");
        let mut diag = self.diagnostic(
            source,
            line,
            col,
            format!("Avoid stubbing using `{name}`."),
        );
        diag.highlight_length = meth.end_byte().saturating_sub(meth.start_byte()).max(1);
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MessageChain, "cops/rspec/message_chain");
}