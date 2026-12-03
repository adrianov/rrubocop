//! Rails/RelativeDateConstant — don't assign relative dates to constants.

mod parts;
mod replace;

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use parts::{const_assign_parts, op_assign_hit};
use replace::method_def_hit;

pub struct RelativeDateConstant;

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if node.kind() == "operator_assignment" {
        return op_assign_hit(source, node);
    }
    let (left, right, method) = const_assign_parts(source, node)?;
    let name = std::str::from_utf8(method).unwrap_or("ago");
    let msg = format!("Do not assign `{name}` to constants as it will be evaluated only once.");
    if left.kind() == "constant" {
        Some(method_def_hit(source, node, left, right, msg))
    } else {
        Some(Hit::node(node, msg))
    }
}

impl Cop for RelativeDateConstant {
    fn name(&self) -> &'static str {
        "Rails/RelativeDateConstant"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment", "operator_assignment"]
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
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RelativeDateConstant, "cops/rails/relative_date_constant");
}
