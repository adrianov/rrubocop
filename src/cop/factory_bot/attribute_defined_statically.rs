//! FactoryBot/AttributeDefinedStatically — declare attribute values as blocks.

use tree_sitter::Node;

use super::support::{Arg, call_args, parenthesized, report, safe_navigation, span};
use crate::cop::shared::{call_method_name, call_receiver, named_kids, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct AttributeDefinedStatically;

const DEFINING: &[&[u8]] = &[
    b"factory",
    b"ignore",
    b"trait",
    b"traits_for_enum",
    b"transient",
];

/// Factory DSL and `Object` methods that are never attributes.
const RESERVED: &[&[u8]] = &[
    b"add_attribute",
    b"after",
    b"association",
    b"before",
    b"callback",
    b"ignore",
    b"initialize_with",
    b"sequence",
    b"skip_create",
    b"to_create",
    b"__send__",
    b"__id__",
    b"nil?",
    b"send",
    b"object_id",
    b"extend",
    b"instance_eval",
    b"initialize",
    b"block_given?",
    b"raise",
    b"caller",
    b"method",
    b"factory",
    b"trait",
    b"traits_for_enum",
    b"transient",
];

/// First plain block parameter name (`|f|`), if any.
fn first_param<'s>(source: &'s SourceFile, block: Node<'_>) -> Option<&'s [u8]> {
    let params = block.child_by_field_name("parameters")?;
    let first = named_kids(params).into_iter().next()?;
    (first.kind() == "identifier").then(|| node_bytes(source, first))
}

/// Statements RuboCop treats as the factory body: all of them, or a lone call.
fn body_statements(block: Node<'_>) -> Vec<Node<'_>> {
    let Some(body) = block.child_by_field_name("body") else {
        return Vec::new();
    };
    let statements: Vec<_> = named_kids(body)
        .into_iter()
        .filter(|n| n.kind() != "comment")
        .collect();
    match statements[..] {
        [only] if only.kind() != "call" => Vec::new(),
        _ => statements,
    }
}

/// Implicit `self` or the block's own parameter (`f.name 1`).
fn own_receiver(source: &SourceFile, call: Node<'_>, param: Option<&[u8]>) -> bool {
    match call_receiver(call) {
        None => true,
        Some(recv) if recv.kind() == "self" => true,
        Some(recv) => recv.kind() == "identifier" && param == Some(node_bytes(source, recv)),
    }
}

/// `{ factory: ... }` as the first argument marks an association.
fn association(source: &SourceFile, first: &Arg<'_>) -> bool {
    first
        .pairs()
        .into_iter()
        .any(|pair| super::support::pair_key_is(source, pair, "factory"))
}

/// Arguments of a statically defined attribute, or `None` when it is fine.
fn is_plain_attr(source: &SourceFile, call: Node<'_>) -> bool {
    let Some(method) = call_method_name(source, call) else {
        return false;
    };
    call.kind() == "call"
        && call.child_by_field_name("block").is_none()
        && !safe_navigation(call)
        && !RESERVED.contains(&method)
}

fn static_args<'a>(
    source: &SourceFile,
    call: Node<'a>,
    param: Option<&[u8]>,
) -> Option<Vec<Arg<'a>>> {
    if !is_plain_attr(source, call) || !own_receiver(source, call, param) {
        return None;
    }
    let args = call_args(call);
    if args.iter().all(|a| a.nodes[0].kind() == "block_argument") || association(source, &args[0])
    {
        return None;
    }
    Some(args)
}

/// Source of the attribute with its first argument moved into `{ }`.
fn braced(source: &SourceFile, call: Node<'_>, first: &Arg<'_>) -> String {
    let (open, close) = if first.bare_hash() {
        ("{ { ", " } }")
    } else {
        ("{ ", " }")
    };
    let (start, end) = (call.start_byte(), call.end_byte());
    let Some(list) = call
        .child_by_field_name("arguments")
        .filter(|_| parenthesized(call))
    else {
        let (a, b) = (first.start(), first.end());
        return format!(
            "{}{open}{}{close}{}",
            span(source, start, a),
            span(source, a, b),
            span(source, b, end)
        );
    };
    let (lparen, rparen) = (list.start_byte(), list.end_byte() - 1);
    format!(
        "{} {open}{}{close}{}",
        span(source, start, lparen),
        span(source, lparen + 1, rparen),
        span(source, rparen + 1, end)
    )
}

impl Cop for AttributeDefinedStatically {
    fn name(&self) -> &'static str {
        "FactoryBot/AttributeDefinedStatically"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        &[
            "**/spec/factories.rb",
            "**/spec/factories/**/*.rb",
            "**/test/factories.rb",
            "**/test/factories/**/*.rb",
            "**/features/support/factories/**/*.rb",
        ]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        DEFINING
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(block) = node.child_by_field_name("block") else {
            return;
        };
        let param = first_param(source, block);
        for call in body_statements(block) {
            let Some(args) = static_args(source, call, param) else {
                continue;
            };
            let (start, end) = (call.start_byte(), call.end_byte());
            report(
                self,
                source,
                (start, end),
                "Use a block to declare attribute values.".to_string(),
                (start, end, braced(source, call, &args[0])),
                &mut corrections,
                diagnostics,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        AttributeDefinedStatically,
        "cops/factory_bot/attribute_defined_statically"
    );
}
