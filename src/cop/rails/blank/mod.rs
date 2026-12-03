//! Rails/Blank — prefer `blank?` over `!present?` / related forms.

mod common;
mod nil_or_empty;
mod not_present;
mod unless_present;

use tree_sitter::Node;

use super::util::emit_opt;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use common::cfg_bool;

pub struct Blank;

impl Cop for Blank {
    fn name(&self) -> &'static str {
        "Rails/Blank"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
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
            "unary" if cfg_bool(config, "NotPresent") => not_present::offense(source, node),
            "unless" | "unless_modifier" if cfg_bool(config, "UnlessPresent") => {
                unless_present::offense(source, node)
            }
            "binary" if cfg_bool(config, "NilOrEmpty") => nil_or_empty::offense(source, node),
            _ => None,
        };
        emit_opt(self, source, hit, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Blank, "cops/rails/blank");
}
