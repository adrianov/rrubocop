//! Rails/DeprecatedActiveModelErrorsMethods — no direct `errors` hash manipulation.

use tree_sitter::Node;

use super::util::{Hit, emit};
use crate::cop::shared::{call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct DeprecatedActiveModelErrorsMethods;

mod detect;

const MSG: &str = "Avoid manipulating ActiveModel errors as hash directly.";

const AUTOCORRECTABLE: &[&[u8]] = &[b"<<", b"clear", b"keys"];

/// Any method-call-ish node (`call` here; `element_reference` for `x[:k]`).
fn is_send(node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "element_reference")
}

fn send_method<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    match node.kind() {
        "element_reference" => Some(b"[]"),
        _ => call_method_name(source, node),
    }
}

/// Receiver of a call (`receiver` field) or element reference (`object` field).
fn send_receiver<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("receiver")
        .or_else(|| node.child_by_field_name("object"))
}

fn first_argument<'a>(node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() == "element_reference" {
        let mut cur = node.walk();
        return node
            .named_children(&mut cur)
            .find(|n| n.kind() != "object" && n.kind() != "comment");
    }
    let args = node.child_by_field_name("arguments")?;
    let mut cur = args.walk();
    args.named_children(&mut cur)
        .find(|n| !matches!(n.kind(), "," | "comment"))
}

fn skip_autocorrect(source: &SourceFile, node: Node<'_>, method: &[u8]) -> bool {
    if !AUTOCORRECTABLE.iter().any(|m| *m == method) {
        return true;
    }
    let receiver = match node.kind() {
        "call" => node.child_by_field_name("receiver"),
        "binary" => node.child_by_field_name("left"),
        _ => None,
    };
    let Some(recv2) = receiver.and_then(send_receiver) else {
        return false;
    };
    is_send(recv2) && send_method(source, recv2) == Some(b"details") && method == b"<<"
}

fn offense_range(source: &SourceFile, node: Node<'_>) -> (usize, usize) {
    let mut receiver = match node.kind() {
        "call" => node.child_by_field_name("receiver"),
        "binary" => node.child_by_field_name("left"),
        _ => None,
    };
    while let Some(recv) = receiver {
        if is_send(recv)
            && send_method(source, recv) != Some(b"errors")
            && send_receiver(recv).is_some()
        {
            receiver = send_receiver(recv);
        } else {
            break;
        }
    }
    let start = receiver.map(|r| r.end_byte()).unwrap_or(0);
    (start, node.end_byte())
}

/// `.add(key, value)` / `.delete(key)` replacement after `errors`.
fn correction_for_method<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    method: &[u8],
    key: &str,
) -> Option<String> {
    match method {
        b"<<" => {
            let value = match node.kind() {
                "binary" => node.child_by_field_name("right"),
                _ => first_argument(node),
            }?;
            Some(format!(".add({}, {})", key, node_text_of(source, value)))
        }
        b"clear" => Some(format!(".delete({})", key)),
        _ => None,
    }
}

fn correction<'a>(source: &'a SourceFile, node: Node<'a>, method: &[u8]) -> Option<String> {
    if method == b"keys" {
        return Some(".attribute_names".to_string());
    }
    let receiver = match node.kind() {
        "call" => node.child_by_field_name("receiver"),
        "binary" => node.child_by_field_name("left"),
        _ => None,
    }?;
    let key = node_text_of(source, first_argument(receiver)?);
    correction_for_method(source, node, method, &key)
}

fn node_text_of(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(node_bytes(source, node)).into_owned()
}

/// Diagnostic hit for a matched manipulation, with edits when correctable.
fn report_hit(source: &SourceFile, node: Node<'_>, method: &[u8]) -> Hit {
    if skip_autocorrect(source, node, method) {
        return Hit::node(node, MSG.to_string());
    }
    let (start, end) = offense_range(source, node);
    match correction(source, node, method) {
        Some(text) => Hit::node(node, MSG.to_string()).edit(start, end, text),
        None => Hit::node(node, MSG.to_string()),
    }
}

fn check_node_impl(
    cop: &DeprecatedActiveModelErrorsMethods,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if !matches!(node.kind(), "call" | "binary" | "assignment") {
        return;
    }
    let inside_model = source.path_str().contains("/models/");
    let Some(method) = detect::matched_node(source, node, inside_model) else {
        return;
    };
    let hit = report_hit(source, node, method);
    emit(cop, source, hit, diagnostics, corrections);
}

impl Cop for DeprecatedActiveModelErrorsMethods {
    fn name(&self) -> &'static str {
        "Rails/DeprecatedActiveModelErrorsMethods"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "binary", "assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_node_impl(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        DeprecatedActiveModelErrorsMethods,
        "cops/rails/deprecated_active_model_errors_methods"
    );

    #[test]
    fn offense_outside_model_file() {
        crate::testutil::assert_cop_offenses_full(
            &DeprecatedActiveModelErrorsMethods,
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/cops/rails/deprecated_active_model_errors_methods/offense_outside.rb"
            )),
        );
    }
}
