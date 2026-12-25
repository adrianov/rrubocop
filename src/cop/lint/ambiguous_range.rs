use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/AmbiguousRange — ranges whose boundaries need parentheses.
pub struct AmbiguousRange;

const MSG: &str = "Wrap complex range boundaries with parentheses to avoid ambiguity.";

/// Kinds accepted as range boundaries without parentheses.
const ACCEPTED_KINDS: &[&str] = &[
    "parenthesized_statements",
    "unary",
    "integer",
    "float",
    "string",
    "rational",
    "simple_symbol",
    "symbol",
    "delimited_symbol",
    "character",
    "true",
    "false",
    "nil",
    "array",
    "hash",
    "identifier",
    "instance_variable",
    "class_variable",
    "global_variable",
    "constant",
    "scope_resolution",
    "self",
];

/// RuboCop basic-literal receiver kinds (`2.to_a` must be parenthesized).
fn is_basic_literal(node: Node<'_>) -> bool {
    let mut has_interp = false;
    fn walk(node: Node<'_>, interp: &mut bool) {
        if node.kind() == "interpolation" {
            *interp = true;
        }
        let mut cur = node.walk();
        for child in node.children(&mut cur) {
            walk(child, interp);
        }
    }
    walk(node, &mut has_interp);
    if has_interp {
        return false;
    }
    matches!(
        node.kind(),
        "integer" | "float" | "string" | "simple_symbol" | "symbol" | "delimited_symbol"
            | "character" | "true" | "false" | "nil"
    )
}

fn acceptable(node: Node<'_>, require_chain_parens: bool) -> bool {
    match node.kind() {
        k if ACCEPTED_KINDS.contains(&k) => true,
        // `h[:k]` — the `[]` operator call.
        "element_reference" => !require_chain_parens,
        "call" => match node.child_by_field_name("receiver") {
            None => true,
            Some(receiver) => !is_basic_literal(receiver) && !require_chain_parens,
        },
        _ => false,
    }
}

fn check_boundary(
    cop: &AmbiguousRange,
    source: &SourceFile,
    boundary: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let text = String::from_utf8_lossy(&source.as_bytes()[boundary.start_byte()..boundary.end_byte()])
        .into_owned();
    let (line, col) = source.offset_to_line_col(boundary.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    if let Some(corr) = corrections.as_mut() {
        corr.push(Correction {
            start: boundary.start_byte(),
            end: boundary.end_byte(),
            replacement: format!("({text})"),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for AmbiguousRange {
    fn name(&self) -> &'static str {
        "Lint/AmbiguousRange"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["range"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let require_chain_parens = config.get_bool("RequireParenthesesForMethodChains", false);
        for side in ["begin", "end"] {
            let Some(boundary) = node.child_by_field_name(side) else {
                continue;
            };
            if acceptable(boundary, require_chain_parens) {
                continue;
            }
            check_boundary(self, source, boundary, diagnostics, &mut corrections);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(AmbiguousRange, "cops/lint/ambiguous_range");

    #[test]
    fn method_chain_boundaries_when_required() {
        let mut cfg = CopConfig::default();
        cfg.options.insert(
            "RequireParenthesesForMethodChains".into(),
            serde_yml::Value::Bool(true),
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &AmbiguousRange,
            b"a.foo..b.bar\n^^^^^ Lint/AmbiguousRange: Wrap complex range boundaries with parentheses to avoid ambiguity.\n       ^^^^^ Lint/AmbiguousRange: Wrap complex range boundaries with parentheses to avoid ambiguity.\nself.foo..z\n^^^^^^^^^ Lint/AmbiguousRange: Wrap complex range boundaries with parentheses to avoid ambiguity.\nh[:k]..z\n^^^^^ Lint/AmbiguousRange: Wrap complex range boundaries with parentheses to avoid ambiguity.\nfoo..bar\n",
            cfg.clone(),
        );
        // Plain ranges stay clean even with the stricter option on.
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &AmbiguousRange,
            b"foo..bar\n1..2\n'a'..'z'\n",
            cfg,
        );
    }
}
