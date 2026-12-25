//! Rails/ActionControllerTestCase — prefer `ActionDispatch::IntegrationTest`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ActionControllerTestCase;

const MSG: &str = "Use `ActionDispatch::IntegrationTest` instead.";

fn superclass_const<'a>(class_node: Node<'a>) -> Option<Node<'a>> {
    let superclass = class_node.child_by_field_name("superclass")?;
    superclass.named_child(0)
}

fn check_class(
    cop: &ActionControllerTestCase,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(parent_class) = superclass_const(node) else {
        return;
    };
    let bytes = node_bytes(source, parent_class);
    let is_test_case = match parent_class.kind() {
        "constant" => bytes == b"ActionController::TestCase",
        "scope_resolution" => {
            let stripped = bytes.strip_prefix(b"::").unwrap_or(bytes);
            stripped == b"ActionController::TestCase"
        }
        _ => false,
    };
    if !is_test_case {
        return;
    }
    emit_opt(
        cop,
        source,
        Some(
            Hit::node(parent_class, MSG.to_string()).edit(
                parent_class.start_byte(),
                parent_class.end_byte(),
                "ActionDispatch::IntegrationTest",
            ),
        ),
        diagnostics,
        corrections,
    );
}

impl Cop for ActionControllerTestCase {
    fn name(&self) -> &'static str {
        "Rails/ActionControllerTestCase"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/test/**/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_class(
            self,
            source,
            node,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        ActionControllerTestCase,
        "cops/rails/action_controller_test_case"
    );
}
