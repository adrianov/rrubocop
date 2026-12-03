//! Style/OptionalArguments — optional params must trail required ones.

use tree_sitter::Node;

use crate::cop::shared::named_kids;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct OptionalArguments;

const MSG: &str = "Optional arguments should appear at the end of the argument list.";

impl Cop for OptionalArguments {
    fn name(&self) -> &'static str {
        "Style/OptionalArguments"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method", "singleton_method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(params) = node.child_by_field_name("parameters") else {
            return;
        };
        for opt in misplaced_optionals(params) {
            let (line, col) = source.offset_to_line_col(opt.start_byte());
            diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
        }
    }
}

fn misplaced_optionals(params: Node<'_>) -> Vec<Node<'_>> {
    let kids = named_kids(params);
    let Some(max_arg) = kids
        .iter()
        .enumerate()
        .filter(|(_, n)| n.kind() == "identifier")
        .map(|(i, _)| i)
        .max()
    else {
        return Vec::new();
    };
    kids.iter()
        .enumerate()
        .filter(|(i, n)| n.kind() == "optional_parameter" && *i < max_arg)
        .map(|(_, n)| *n)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(OptionalArguments, "cops/style/optional_arguments");
}
