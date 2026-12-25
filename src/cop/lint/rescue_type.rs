//! Lint/RescueType — literal rescue arguments that cause `TypeError`.

use tree_sitter::Node;

use crate::cop::shared::{named_kids, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/RescueType.
pub struct RescueType;

const INVALID_KINDS: &[&str] = &[
    "array",
    "string",
    "float",
    "hash",
    "nil",
    "integer",
    "simple_symbol",
];

impl Cop for RescueType {
    fn name(&self) -> &'static str {
        "Lint/RescueType"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["rescue"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(exceptions) = node.child_by_field_name("exceptions") else {
            return;
        };
        let kids = named_kids(exceptions);
        let invalid: Vec<&[u8]> = invalid_source_bytes(source, &kids);
        if invalid.is_empty() {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let msg = message(&invalid);
        diagnostics.push(self.diagnostic(source, line, col, msg));
        push_replace(
            &mut corrections,
            node.end_byte(),
            exceptions.end_byte(),
            replacement(source, &kids),
            self.name(),
        );
    }
}

/// The clause operands that are raw values/literals instead of exception classes.
fn invalid_source_bytes<'a>(source: &'a SourceFile, kids: &'a [Node<'a>]) -> Vec<&'a [u8]> {
    kids.iter()
        .filter(|e| INVALID_KINDS.contains(&e.kind()))
        .map(|e| node_bytes(source, *e))
        .collect()
}

fn message(invalid: &[&[u8]]) -> String {
    let sources = invalid
        .iter()
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .collect::<Vec<_>>()
        .join(", ");
    format!("Rescuing from `{sources}` will raise a `TypeError` instead of catching the actual exception.")
}

fn replacement(source: &SourceFile, kids: &[Node<'_>]) -> String {
    let valid: Vec<&[u8]> = kids
        .iter()
        .filter(|e| !INVALID_KINDS.contains(&e.kind()))
        .map(|e| node_bytes(source, *e))
        .collect();
    if valid.is_empty() {
        String::new()
    } else {
        format!(
            " {}",
            valid
                .iter()
                .map(|v| String::from_utf8_lossy(v))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RescueType, "cops/lint/rescue_type");

    #[test]
    fn no_offense_variants() {
        let src = b"\
begin
  bar
rescue
  baz
end
def foo
  bar
rescue NameError
  baz
end
begin
  a
rescue NameError, StandardError => e
  b
end
";
        crate::testutil::assert_cop_no_offenses_full(&RescueType, src);
    }
}
