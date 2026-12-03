//! Rails/Present — prefer `present?` over `!blank?` / `unless blank?`.

mod common;
mod not_blank;
mod not_nil_and;
mod unless_blank;

use tree_sitter::Node;

use super::util::emit_opt;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use common::cfg_bool;

pub struct Present;

impl Cop for Present {
    fn name(&self) -> &'static str {
        "Rails/Present"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["unary", "unless", "unless_modifier", "binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let hit = match node.kind() {
            "unary" if cfg_bool(config, "NotBlank") => not_blank::offense(source, node),
            "unless" | "unless_modifier" if cfg_bool(config, "UnlessBlank") => {
                unless_blank::offense(source, node)
            }
            "binary" if cfg_bool(config, "NotNilAndNotEmpty") => {
                not_nil_and::offense(source, node)
            }
            _ => None,
        };
        emit_opt(self, source, hit, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Present, "cops/rails/present");
}
