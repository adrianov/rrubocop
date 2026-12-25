//! Lint/SafeNavigationWithEmpty — `foo&.empty?` in conditionals traps on `nil`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, call_safe_navigation, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/SafeNavigationWithEmpty.
pub struct SafeNavigationWithEmpty;

const MSG: &str = "Avoid calling `empty?` with the safe navigation operator in conditionals.";

impl Cop for SafeNavigationWithEmpty {
    fn name(&self) -> &'static str {
        "Lint/SafeNavigationWithEmpty"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "unless", "if_modifier", "unless_modifier"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(condition) = node.child_by_field_name("condition") else {
            return;
        };
        let Some(receiver) = redundant_csend_receiver(source, condition) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(condition.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
        push_replace(
            &mut corrections,
            condition.start_byte(),
            condition.end_byte(),
            guard_text(source, receiver),
            self.name(),
        );
    }
}

/// `foo&.empty?` whose receiver is a plausible method call (not a literal).
fn redundant_csend_receiver<'a>(
    source: &SourceFile,
    condition: Node<'a>,
) -> Option<Node<'a>> {
    if !call_safe_navigation(condition) {
        return None;
    }
    if call_method_name(source, condition) != Some(b"empty?") {
        return None;
    }
    // The receiver must itself be a method call, not a literal.
    let receiver = call_receiver(condition)?;
    matches!(receiver.kind(), "identifier" | "call" | "element_reference").then_some(receiver)
}

fn guard_text(source: &SourceFile, receiver: Node<'_>) -> String {
    let receiver_src = String::from_utf8_lossy(node_bytes(source, receiver));
    format!("{receiver_src} && {receiver_src}.empty?")
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SafeNavigationWithEmpty, "cops/lint/safe_navigation_with_empty");

    #[test]
    fn no_offense_variants() {
        let src = b"\
return if foo && foo.empty?
return if foo.empty? && bar
x = foo&.empty?
if bar&.baz
  1
end
return if 'x'.empty?
";
        crate::testutil::assert_cop_no_offenses_full(&SafeNavigationWithEmpty, src);
    }
}
