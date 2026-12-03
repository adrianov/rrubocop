//! Rails/HttpStatus — symbolic vs numeric HTTP status codes.

mod status;
mod style;

use tree_sitter::Node;

use super::super::util::emit;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use status::status_nodes;
use style::{numeric_hit, symbolic_hit};

pub struct HttpStatus;

fn style(config: &CopConfig) -> &str {
    config.get_str("EnforcedStyle", "symbolic")
}

impl Cop for HttpStatus {
    fn name(&self) -> &'static str {
        "Rails/HttpStatus"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[
            b"render",
            b"redirect_to",
            b"head",
            b"assert_response",
            b"assert_redirected_to",
        ]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let symbolic = style(config) != "numeric";
        for status in status_nodes(source, node) {
            let hit = if symbolic {
                symbolic_hit(source, status)
            } else {
                numeric_hit(source, status)
            };
            if let Some(hit) = hit {
                emit(self, source, hit, diagnostics, &mut corrections);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HttpStatus, "cops/rails/http_status");
}
