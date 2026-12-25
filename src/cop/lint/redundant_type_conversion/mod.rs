//! Lint/RedundantTypeConversion — redundant `to_*` conversions on same-type receivers.

mod constructors;

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

use constructors::constructor;

/// Lint/RedundantTypeConversion.
pub struct RedundantTypeConversion;

const CONVERSION_METHODS: &[&[u8]] = &[
    b"to_s", b"to_sym", b"to_i", b"to_f", b"to_d", b"to_r", b"to_c", b"to_a", b"to_h", b"to_set",
];

impl Cop for RedundantTypeConversion {
    fn name(&self) -> &'static str {
        "Lint/RedundantTypeConversion"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        CONVERSION_METHODS
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(method) = call_method_name(source, node) else {
            return;
        };
        if hash_or_set_with_block(source, node, method) {
            return;
        }
        let receiver = find_receiver(node);
        if !redundant_for(source, receiver, method) {
            return;
        }
        emit_offense(self, source, node, method, &mut corrections, diagnostics);
    }
}

/// The `to_*` call is redundant under any of the cop's four detections.
fn redundant_for(source: &SourceFile, receiver: Option<Node<'_>>, method: &[u8]) -> bool {
    literal_receiver(receiver, method)
        || constructor(source, receiver, method)
        || chained_conversion(source, receiver, method)
        || chained_to_typed_method(source, receiver, method)
}

fn emit_offense(
    cop: &RedundantTypeConversion,
    source: &SourceFile,
    node: Node<'_>,
    method: &[u8],
    corrections: &mut Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(selector) = method_node(node) else {
        return;
    };
    let msg = format!("Redundant `{}` detected.", String::from_utf8_lossy(method));
    let (line, col) = source.offset_to_line_col(selector.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, msg));
    if let Some(dot) = dot_token(source, node) {
        push_replace(corrections, dot.start_byte(), selector.end_byte(), "", cop.name());
    }
}

/// `{}.to_h { }` / `[].to_h(&:symbolize)` are not redundant.
fn hash_or_set_with_block(_source: &SourceFile, node: Node<'_>, method: &[u8]) -> bool {
    if !matches!(method, b"to_h" | b"to_set") {
        return false;
    }
    has_block(node) || last_argument_is_block_pass(node)
}

fn has_block(node: Node<'_>) -> bool {
    node.children(&mut node.walk())
        .any(|c| c.is_named() && matches!(c.kind(), "block" | "do_block"))
}

fn last_argument_is_block_pass(node: Node<'_>) -> bool {
    argument_nodes(node)
        .last()
        .is_some_and(|a| a.kind() == "block_argument")
}

fn find_receiver(node: Node<'_>) -> Option<Node<'_>> {
    let mut receiver = call_receiver(node)?;
    while receiver.kind() == "parenthesized_statements" {
        let inner = receiver.named_child(0)?;
        if receiver.named_child_count() != 1 {
            break;
        }
        receiver = inner;
    }
    Some(receiver)
}

fn literal_receiver(receiver: Option<Node<'_>>, method: &[u8]) -> bool {
    let Some(receiver) = receiver else {
        return false;
    };
    text_literal(receiver.kind(), method) || scalar_literal(receiver.kind(), method)
}

fn text_literal(kind: &str, method: &[u8]) -> bool {
    match method {
        b"to_s" => matches!(kind, "string" | "heredoc_body"),
        b"to_sym" => matches!(
            kind,
            "simple_symbol" | "dynamic_symbol" | "interpolated_symbol"
        ),
        _ => false,
    }
}

fn scalar_literal(kind: &str, method: &[u8]) -> bool {
    match method {
        b"to_i" => kind == "integer",
        b"to_f" => kind == "float",
        b"to_r" => kind == "rational",
        b"to_c" => kind == "complex",
        b"to_a" => kind == "array",
        b"to_h" => kind == "hash",
        _ => false,
    }
}

fn chained_conversion(source: &SourceFile, receiver: Option<Node<'_>>, method: &[u8]) -> bool {
    receiver
        .filter(|r| r.kind() == "call")
        .is_some_and(|r| call_method_name(source, r) == Some(method))
}

/// `foo.inspect.to_s` / `foo.to_json.to_s` — the receiver already produces text.
fn chained_to_typed_method(source: &SourceFile, receiver: Option<Node<'_>>, method: &[u8]) -> bool {
    if method != b"to_s" {
        return false;
    }
    receiver
        .filter(|r| r.kind() == "call")
        .is_some_and(|r| matches!(call_method_name(source, r), Some(b"inspect" | b"to_json")))
}

fn dot_token<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    node.children(&mut node.walk())
        .find(|c| !c.is_named() && matches!(node_bytes(source, *c), b"." | b"&."))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantTypeConversion, "cops/lint/redundant_type_conversion");

    #[test]
    fn no_offense_variants() {
        let src = b"\
foo.to_s
foo.bar.to_s
Integer(var, exception: false).to_i
[].map(&:to_s)
Hash[x].to_h { |k, v| [k, v] }
Set[x].to_set(&:foo)
x&.foo.to_s
";
        crate::testutil::assert_cop_no_offenses_full(&RedundantTypeConversion, src);
    }
}
