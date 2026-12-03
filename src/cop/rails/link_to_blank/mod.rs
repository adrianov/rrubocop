//! Rails/LinkToBlank — `target: _blank` needs `rel` with noopener.

mod offense;
mod pairs;

use tree_sitter::Node;

use super::util::emit_opt;
use crate::cop::shared::call_method_name;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct LinkToBlank;

impl Cop for LinkToBlank {
    fn name(&self) -> &'static str {
        "Rails/LinkToBlank"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"link_to", b"link_to_if", b"link_to_unless"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(method) = call_method_name(source, node) else {
            return;
        };
        if !matches!(method, b"link_to" | b"link_to_if" | b"link_to_unless") {
            return;
        }
        emit_opt(
            self,
            source,
            offense::offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(LinkToBlank, "cops/rails/link_to_blank");
}
