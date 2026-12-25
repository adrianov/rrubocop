//! Lint/RegexpAsCondition — regexp literal matching `$_` implicitly in conditions.

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/RegexpAsCondition.
pub struct RegexpAsCondition;

const MSG: &str = "Do not use regexp literal as a condition. The regexp literal matches `$_` implicitly.";

impl Cop for RegexpAsCondition {
    fn name(&self) -> &'static str {
        "Lint/RegexpAsCondition"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["regex"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !in_condition(source, node) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
        push_replace(
            &mut corrections,
            node.end_byte(),
            node.end_byte(),
            " =~ $_",
            self.name(),
        );
    }
}

fn in_condition(_source: &SourceFile, node: Node<'_>) -> bool {
    let mut expr = node;
    while let Some(parent) = expr.parent() {
        if parent.kind() == "parenthesized_statements" && parent.named_child_count() == 1 {
            expr = parent;
            continue;
        }
        return is_conditional_kind(parent.kind())
            && parent.child_by_field_name("condition") == Some(expr);
    }
    false
}

fn is_conditional_kind(kind: &str) -> bool {
    matches!(
        kind,
        "if"
            | "unless"
            | "while"
            | "until"
            | "if_modifier"
            | "unless_modifier"
            | "while_modifier"
            | "until_modifier"
            | "conditional"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RegexpAsCondition, "cops/lint/regexp_as_condition");

    #[test]
    fn no_offense_variants() {
        let src = b"\
if /foo/ =~ bar
  x
end
if x
  /foo/
end
val = /foo/
if bar.match(/foo/)
  x
end
";
        crate::testutil::assert_cop_no_offenses_full(&RegexpAsCondition, src);
    }
}
