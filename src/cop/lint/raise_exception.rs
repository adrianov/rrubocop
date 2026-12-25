//! Lint/RaiseException — `raise`/`fail` with `Exception` should use `StandardError`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/RaiseException.
pub struct RaiseException;

const MSG: &str = "Use `StandardError` over `Exception`.";
const DEFAULT_ALLOWED_NAMESPACES: &[&str] = &["Gem"];

impl Cop for RaiseException {
    fn name(&self) -> &'static str {
        "Lint/RaiseException"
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
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"raise", b"fail"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if call_receiver(node).is_some() {
            return;
        }
        check_args(self, source, node, config, diagnostics, &mut corrections);
    }
}

fn check_args(
    cop: &RaiseException,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(first) = argument_nodes(node).first().copied() else {
        return;
    };
    if let Some((const_node, cbase)) = bare_exception_const(source, first) {
        if !cbase && allowed_implicit_namespace(source, node, config) {
            return;
        }
        report(cop, source, const_node, cbase, diagnostics, corrections);
    } else if let Some(const_node) = exception_new_const(source, first) {
        report(cop, source, const_node, false, diagnostics, corrections);
    }
}

/// `Exception` (bare) or `::Exception` (cbase) as a value.
fn bare_exception_const<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, bool)> {
    match node.kind() {
        "constant" => (node_bytes(source, node) == b"Exception").then_some((node, false)),
        "scope_resolution" => {
            let has_namespace = node.child_by_field_name("scope").is_some();
            let name = node.child_by_field_name("name")?;
            (!has_namespace && node_bytes(source, name) == b"Exception").then_some((name, true))
        }
        _ => None,
    }
}

/// Receiver of `Exception.new(...)`.
fn exception_new_const<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() != "call" || call_method_name(source, node) != Some(b"new") {
        return None;
    }
    let recv = call_receiver(node)?;
    bare_exception_const(source, recv).map(|(c, _)| c)
}

fn allowed_implicit_namespace(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    let mut parent = node.parent();
    while let Some(p) = parent {
        if p.kind() == "module" {
            let name = p
                .child_by_field_name("name")
                .or_else(|| p.named_child(0))
                .map(|n| node_bytes(source, n));
            let allowed = allowed_namespaces(config);
            return name.is_some_and(|n| allowed.iter().any(|a| a.as_bytes() == n));
        }
        parent = p.parent();
    }
    false
}

fn allowed_namespaces(config: &CopConfig) -> Vec<String> {
    config
        .options
        .get("AllowedImplicitNamespaces")
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_else(|| DEFAULT_ALLOWED_NAMESPACES.iter().map(|s| s.to_string()).collect())
}

fn report(
    cop: &RaiseException,
    source: &SourceFile,
    const_node: Node<'_>,
    cbase: bool,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(const_node.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, MSG.to_string()));
    let replacement = if cbase { "::StandardError" } else { "StandardError" };
    push_replace(
        corrections,
        const_node.start_byte(),
        const_node.end_byte(),
        replacement,
        cop.name(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RaiseException, "cops/lint/raise_exception");

    #[test]
    fn no_offense_variants() {
        let src = b"\
raise StandardError, 'msg'
raise MyError.new
raise Foo::Exception
fail CustomException
raise 'bare string'
";
        crate::testutil::assert_cop_no_offenses_full(&RaiseException, src);
    }

    #[test]
    fn allowed_implicit_namespace_config() {
        let mut config = CopConfig::default();
        config.options.insert(
            "AllowedImplicitNamespaces".into(),
            serde_yml::Value::from(vec!["Foo"]),
        );
        let src = b"\
module Foo
  def self.foo
    raise Exception
  end
end
";
        crate::testutil::assert_cop_no_offenses_full_with_config(&RaiseException, src, config);
    }
}
