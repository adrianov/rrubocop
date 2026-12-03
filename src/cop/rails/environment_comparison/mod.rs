//! Rails/EnvironmentComparison — prefer `Rails.env.production?` over `==`.

mod detect;

use tree_sitter::Node;

use super::util::emit_opt;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EnvironmentComparison;

impl Cop for EnvironmentComparison {
    fn name(&self) -> &'static str {
        "Rails/EnvironmentComparison"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            detect::offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EnvironmentComparison, "cops/rails/environment_comparison");
}
