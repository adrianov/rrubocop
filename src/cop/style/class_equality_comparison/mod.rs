//! Style/ClassEqualityComparison — use `instance_of?` instead of class
//! comparison for equality.

pub(crate) mod class_name;

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ClassEqualityComparison;

const COMPARISONS: &[&[u8]] = &[b"==", b"equal?", b"eql?"];

impl Cop for ClassEqualityComparison {
    fn name(&self) -> &'static str {
        "Style/ClassEqualityComparison"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        // `call` is required for `equal?`/`eql?` name-gated dispatch.
        &["binary", "call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"equal?", b"eql?"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some((receiver, arg)) = comparison_parts(source, node) else {
            return;
        };
        let (Some(receiver), Some(arg)) = (receiver, arg) else {
            return;
        };
        let Some((class_send, _)) = class_name::receiver_chain(source, receiver) else {
            return;
        };
        if class_name::in_allowed_method(source, node, config)
            || class_name::is_interpolated_string(arg)
        {
            return;
        }
        let recv_method = call_method_name(source, receiver).unwrap_or(b"class");
        let suggested = class_name::argument(source, arg, recv_method, node);
        report(self, source, class_send, suggested, diagnostics);
    }
}

/// (receiver, argument) of the class comparison, when the node is one.
fn comparison_parts<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Option<Node<'a>>, Option<Node<'a>>)> {
    match node.kind() {
        "binary" => {
            let is_eq = class_name::anon_operator(source, node).as_deref() == Some(b"==");
            is_eq.then(|| {
                (
                    node.child_by_field_name("left"),
                    node.child_by_field_name("right"),
                )
            })
        }
        _ => {
            let is_comparison = matches!(
                call_method_name(source, node),
                Some(n) if COMPARISONS.contains(&n)
            );
            is_comparison.then(|| (call_receiver(node), argument_nodes(node).first().copied()))
        }
    }
}

fn report(
    cop: &ClassEqualityComparison,
    source: &SourceFile,
    class_send: Node<'_>,
    suggested: Option<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let argument = suggested.as_deref().unwrap_or("");
    let (line, col) = source.offset_to_line_col(class_name::selector_start(class_send));
    diagnostics.push(cop.diagnostic(
        source,
        line,
        col,
        format!(
            "Use `instance_of?{}` instead of comparing classes.",
            if argument.is_empty() {
                String::new()
            } else {
                format!("({argument})")
            }
        ),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ClassEqualityComparison, "cops/style/class_equality_comparison");
}
