//! Style/RedundantInterpolation — prefer `to_s` over `"#{expr}"`.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantInterpolation;

const MSG: &str = "Prefer `to_s` over string interpolation.";

impl Cop for RedundantInterpolation {
    fn name(&self) -> &'static str {
        "Style/RedundantInterpolation"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["string"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(embedded) = single_interpolation(node) else {
            return;
        };
        if skip_string(node) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        diag.highlight_length = node.end_byte() - node.start_byte();
        if let Some(replacement) = autocorrect_to_s(source, embedded) {
            diag.corrected = push_replace(
                &mut corrections,
                node.start_byte(),
                node.end_byte(),
                replacement,
                self.name(),
            );
        }
        diagnostics.push(diag);
    }
}

fn single_interpolation(string: Node<'_>) -> Option<Node<'_>> {
    let kids: Vec<_> = string.named_children(&mut string.walk()).collect();
    match kids.as_slice() {
        [only] if only.kind() == "interpolation" => Some(*only),
        _ => None,
    }
}

fn skip_string(string: Node<'_>) -> bool {
    string.parent().is_some_and(|p| p.kind() == "chained_string")
        || string.parent().is_some_and(|p| {
            p.kind() == "pair"
                && p.child_by_field_name("key")
                    .is_some_and(|k| k.id() == string.id())
        })
}

fn autocorrect_to_s(source: &SourceFile, embedded: Node<'_>) -> Option<String> {
    let inner = embedded.named_children(&mut embedded.walk()).next()?;
    if variable_like(inner) {
        return Some(format!("{}.to_s", text(source, inner)));
    }
    if inner.kind() == "call" && !operator_call(source, inner) {
        return Some(format!("{}.to_s", call_source(source, inner)));
    }
    Some(format!("({}).to_s", text(source, inner)))
}

fn variable_like(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "identifier"
            | "instance_variable"
            | "class_variable"
            | "global_variable"
            | "constant"
            | "scope_resolution"
    )
}

fn operator_call(source: &SourceFile, node: Node<'_>) -> bool {
    node.child_by_field_name("operator")
        .is_some_and(|op| !matches!(node_bytes(source, op), b"&." | b"."))
}

fn call_source(source: &SourceFile, call: Node<'_>) -> String {
    let Some(args) = call.child_by_field_name("arguments") else {
        return text(source, call);
    };
    if text(source, args).starts_with('(') {
        return text(source, call);
    }
    let head = String::from_utf8_lossy(
        &source.as_bytes()[call.start_byte()
            ..call
                .child_by_field_name("method")
                .map(|m| m.end_byte())
                .unwrap_or(args.start_byte())],
    );
    format!("{head}({})", text(source, args))
}

fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(node_bytes(source, node)).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantInterpolation, "cops/style/redundant_interpolation");
}
