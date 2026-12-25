//! Style/OptionalBooleanParameter — keyword args for boolean-default parameters.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct OptionalBooleanParameter;

const DEFAULT_ALLOWED: [&[u8]; 1] = [b"respond_to_missing?"];

fn method_name<'a>(source: &'a SourceFile, node: Node<'a>) -> &'a [u8] {
    node.child_by_field_name("name")
        .map(|n| node_bytes(source, n))
        .unwrap_or(b"")
}

fn allowed_name(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    let name = method_name(source, node);
    DEFAULT_ALLOWED.contains(&name) || {
        config.options.get("AllowedMethods").is_some_and(|v| {
            v.as_sequence().is_some_and(|seq| {
                seq.iter()
                    .any(|x| x.as_str().is_some_and(|s| s.as_bytes() == name))
            })
        })
    }
}

fn is_boolean_default(node: Node<'_>) -> bool {
    node.child_by_field_name("value")
        .is_some_and(|v| matches!(v.kind(), "true" | "false"))
}
fn is_optional_bool(arg: Node<'_>) -> bool {
    arg.kind() == "optional_parameter" && is_boolean_default(arg)
}

fn optional_bool_offense(
    cop: &OptionalBooleanParameter,
    source: &SourceFile,
    arg: Node<'_>,
) -> Diagnostic {
    let name = arg
        .child_by_field_name("name")
        .map(|n| node_text(source, n))
        .unwrap_or_default();
    let default = arg
        .child_by_field_name("value")
        .map(|v| node_text(source, v))
        .unwrap_or_default();
    let original = node_text(source, arg);
    let msg = format!(
        "Prefer keyword arguments for arguments with a boolean default value; use `{name}: {default}` instead of `{original}`."
    );
    let (line, col) = source.offset_to_line_col(arg.start_byte());
    cop.diagnostic(source, line, col, msg)
}

impl Cop for OptionalBooleanParameter {
    fn name(&self) -> &'static str {
        "Style/OptionalBooleanParameter"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method", "singleton_method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        if allowed_name(source, node, config) {
            return;
        }
        let Some(params) = node.child_by_field_name("parameters") else {
            return;
        };
        let mut cur = params.walk();
        for arg in params.named_children(&mut cur) {
            if is_optional_bool(arg) {
                diagnostics.push(optional_bool_offense(self, source, arg));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        OptionalBooleanParameter,
        "cops/style/optional_boolean_parameter"
    );
}
