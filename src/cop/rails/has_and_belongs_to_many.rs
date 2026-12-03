//! Rails/HasAndBelongsToMany — prefer `has_many :through`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct HasAndBelongsToMany;

const MSG: &str = "Prefer `has_many :through` to `has_and_belongs_to_many`.";

impl Cop for HasAndBelongsToMany {
    fn name(&self) -> &'static str {
        "Rails/HasAndBelongsToMany"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"has_and_belongs_to_many"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if call_method_name(source, node) != Some(b"has_and_belongs_to_many") {
            return;
        }
        // RuboCop `command?` — no receiver.
        if call_receiver(node).is_some() {
            return;
        }
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        diag.highlight_length = meth.end_byte().saturating_sub(meth.start_byte()).max(1);
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HasAndBelongsToMany, "cops/rails/has_and_belongs_to_many");
}
