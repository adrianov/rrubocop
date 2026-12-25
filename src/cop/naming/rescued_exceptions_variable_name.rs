//! Naming/RescuedExceptionsVariableName — consistent rescued exception names.
//!
//! Reference: rubocop 1.77.0 Naming/RescuedExceptionsVariableName.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RescuedExceptionsVariableName;

impl Cop for RescuedExceptionsVariableName {
    fn name(&self) -> &'static str {
        "Naming/RescuedExceptionsVariableName"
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
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(var) = node.child_by_field_name("variable") else {
            return;
        };
        let Some(var_name) = exception_var_identifier(var) else {
            return;
        };
        let offending = node_text(source, var_name);
        // Nested rescues: only require the outer rescue to use the configured name.
        if nested_in_rescue(node) {
            return;
        }
        let preferred_base = config.get_str("PreferredName", "e");
        let preferred = preferred_name(&offending, preferred_base);
        if preferred == offending {
            return;
        }
        // Shadowing: a local whose name equals its own preferred name (the
        // configured base with or without a leading underscore) appears in
        // the body — renaming would shadow it.
        if shadows_preferred(source, node, preferred_base) {
            return;
        }
        report_rename(
            self,
            source,
            node,
            var_name,
            &offending,
            &preferred,
            corrections,
            diagnostics,
        );
    }
}

fn report_rename(
    cop: &RescuedExceptionsVariableName,
    source: &SourceFile,
    node: Node<'_>,
    var_name: Node<'_>,
    offending: &str,
    preferred: &str,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, column) = source.offset_to_line_col(var_name.start_byte());
    let msg = format!("Use `{preferred}` instead of `{offending}`.");
    let mut diag = cop.diagnostic(source, line, column, msg);
    if let Some(corr) = corrections.as_deref_mut() {
        corr.push(Correction {
            start: var_name.start_byte(),
            end: var_name.end_byte(),
            replacement: preferred.to_string(),
            cop_name: cop.name(),
            cop_index: 0,
        });
        rename_usages(source, node, offending, preferred, cop.name(), corr);
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn nested_in_rescue(node: Node<'_>) -> bool {
    let mut parent = node.parent();
    while let Some(ancestor) = parent {
        if ancestor.kind() == "rescue" {
            return true;
        }
        parent = ancestor.parent();
    }
    false
}

fn preferred_name(offending: &str, base: &str) -> String {
    if offending.starts_with('_') {
        format!("_{base}")
    } else {
        base.to_string()
    }
}

/// The `exception_variable` node wraps `=> <identifier>`; get the name node.
fn exception_var_identifier<'a>(var: Node<'a>) -> Option<Node<'a>> {
    if var.kind() == "identifier" {
        return Some(var);
    }
    let mut cur = var.walk();
    var.named_children(&mut cur).find(|c| c.kind() == "identifier")
}

/// Approximation of RuboCop's `shadowed_variable_name?`: RuboCop skips when a
/// body lvar `n` satisfies `n == preferred_name(n)` — i.e. any local named
/// exactly `PreferredName` or `_<PreferredName>`.
fn shadows_preferred(source: &SourceFile, node: Node<'_>, base: &str) -> bool {
    let underscored = format!("_{base}");
    let names = [base.as_bytes(), underscored.as_bytes()];
    let mut found = false;
    walk_with_fields(node, &mut |parent_kind, field, child| {
        if child.kind() != "identifier" || is_method_name_position(parent_kind, field) {
            return;
        }
        if names.contains(&node_bytes(source, child)) {
            found = true;
        }
    });
    found
}

fn is_method_name_position(parent_kind: &str, field: Option<&str>) -> bool {
    matches!(parent_kind, "call" | "command" | "command_call") && field == Some("method")
}

/// Visit every node with its parent kind and its field name in that parent.
fn walk_with_fields<'a>(
    node: Node<'a>,
    f: &mut impl FnMut(&str, Option<&str>, Node<'a>),
) {
    for i in 0..node.child_count() {
        let iu = i as u32;
        let Some(child) = node.child(iu) else {
            continue;
        };
        let field = node.field_name_for_child(iu);
        f(node.kind(), field, child);
        walk_with_fields(child, f);
    }
}

fn is_offending_usage(source: &SourceFile, node: Node<'_>, offending: &str) -> bool {
    node.kind() == "identifier"
        && node_bytes(source, node) == offending.as_bytes()
        && !node.parent().is_some_and(|p| {
            matches!(p.kind(), "call" | "command" | "command_call")
                && p.child_by_field_name("method") == Some(node)
        })
}

fn rename_usages(
    source: &SourceFile,
    node: Node<'_>,
    offending: &str,
    preferred: &str,
    cop_name: &'static str,
    corr: &mut Vec<Correction>,
) {
    let Some(body) = node.child_by_field_name("body") else {
        return;
    };
    walk_for_rename(source, body, offending, preferred, cop_name, corr, 1);
}

fn walk_for_rename(
    source: &SourceFile,
    node: Node<'_>,
    offending: &str,
    preferred: &str,
    cop_name: &'static str,
    corr: &mut Vec<Correction>,
    index: usize,
) -> usize {
    let mut index = index;
    if is_offending_usage(source, node, offending) {
        corr.push(Correction {
            start: node.start_byte(),
            end: node.end_byte(),
            replacement: preferred.to_string(),
            cop_name,
            cop_index: index,
        });
        index += 1;
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        index = walk_for_rename(source, child, offending, preferred, cop_name, corr, index);
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RescuedExceptionsVariableName,
        "cops/naming/rescued_exceptions_variable_name"
    );

    #[test]
    fn preferred_name_option() {
        let mut config = CopConfig::default();
        config
            .options
            .insert("PreferredName".into(), serde_yml::Value::String("exception".into()));
        crate::testutil::assert_cop_offenses_full_with_config(
            &RescuedExceptionsVariableName,
            b"begin\n  x\nrescue MyError => e\n                  ^ Naming/RescuedExceptionsVariableName: Use `exception` instead of `e`.\n  puts e\nend",
            config.clone(),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &RescuedExceptionsVariableName,
            b"begin\n  x\nrescue MyError => exception\n  puts exception\nend",
            config,
        );
    }

    #[test]
    fn underscore_prefix_preserved() {
        let mut config = CopConfig::default();
        config
            .options
            .insert("PreferredName".into(), serde_yml::Value::String("exception".into()));
        crate::testutil::assert_cop_offenses_full_with_config(
            &RescuedExceptionsVariableName,
            b"begin\n  x\nrescue MyError => _e\n                  ^ Naming/RescuedExceptionsVariableName: Use `_exception` instead of `_e`.\n  puts _e\nend",
            config,
        );
    }

    #[test]
    fn nested_rescue_body_skipped() {
        // A rescue clause nested inside the outer rescue's body must not be
        // treated as an ancestor of the outer clause: only the inner one is
        // skipped, the outer `exc` is still flagged.
        crate::testutil::assert_cop_offenses_full(
            &RescuedExceptionsVariableName,
            b"begin\n  a\nrescue A => exc\n            ^^^ Naming/RescuedExceptionsVariableName: Use `e` instead of `exc`.\n  begin\n    b\n  rescue B => exc2\n    puts exc2\n  end\n  puts exc\nend",
        );
    }

    #[test]
    fn shadowed_preferred_name_skips_offense() {
        // A local named `e` inside the body would be shadowed by the rename.
        crate::testutil::assert_cop_no_offenses_full(
            &RescuedExceptionsVariableName,
            b"begin\n  y\nrescue MyError => _err\n  tap { |e| puts e }\n  puts _err\nend",
        );
        crate::testutil::assert_cop_no_offenses_full(
            &RescuedExceptionsVariableName,
            b"begin\n  y\nrescue MyError => _err\n  e = 1\n  puts _err\nend",
        );
        // Offense stays when the body only mentions other names.
        crate::testutil::assert_cop_offenses_full(
            &RescuedExceptionsVariableName,
            b"begin\n  y\nrescue MyError => _err\n                  ^^^^ Naming/RescuedExceptionsVariableName: Use `_e` instead of `_err`.\n  puts _err\nend",
        );
    }

    #[test]
    fn sibling_rescue_clauses_both_checked() {
        let diags = crate::testutil::run_cop_full(
            &RescuedExceptionsVariableName,
            b"begin\n  z\nrescue A => e2\n  puts e2\nrescue B => err9\n  puts err9\nend",
        );
        assert_eq!(diags.len(), 2, "{diags:?}");
    }
}
