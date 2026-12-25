//! Super-call analysis for Style/RedundantInitialize.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

/// `(super)`/`super()`-like body: bare `super` node or `call` wrapping one.
pub(crate) fn super_body<'a>(source: &'a SourceFile, body: Node<'a>) -> Option<(bool, Vec<&'a [u8]>)> {
    if body.kind() == "super" {
        return Some((true, Vec::new())); // zsuper
    }
    if !is_super_call(source, body) {
        return None;
    }
    zsuper_form(source, body)
}

fn is_super_call(source: &SourceFile, body: Node<'_>) -> bool {
    body.kind() == "call" && crate::cop::shared::call_method_name(source, body) == Some(b"super")
}

/// `(zsuper, arg names)` — only plain identifier args qualify.
fn zsuper_form<'a>(source: &'a SourceFile, body: Node<'a>) -> Option<(bool, Vec<&'a [u8]>)> {
    let args = crate::cop::shared::argument_nodes(body);
    let names: Vec<&[u8]> = args
        .iter()
        .filter(|a| a.kind() == "identifier")
        .map(|a| node_bytes(source, *a))
        .collect();
    if names.len() != args.len() {
        return None;
    }
    Some((args.is_empty(), names)) // `super()` forwards everything
}

pub(crate) fn same_args<'a>(source: &'a SourceFile, node: Node<'a>, super_args: &[&'a [u8]]) -> bool {
    let Some(parameters) = node.child_by_field_name("parameters") else {
        return super_args.is_empty();
    };
    required_param_names(source, parameters) == super_args
}

/// Direct named children of the parameters node (`arg` equivalents: plain identifiers).
fn required_param_names<'a>(source: &'a SourceFile, parameters: Node<'a>) -> Vec<&'a [u8]> {
    let mut cur = parameters.walk();
    parameters
        .named_children(&mut cur)
        .filter(|c| c.kind() == "identifier")
        .map(|c| node_bytes(source, c))
        .collect()
}

/// Every parameter a plain required one (identifier), like the reference
/// `(args $arg*)` matcher — anything else leaves the initializer alone.
pub(crate) fn all_params_required(node: Node<'_>) -> bool {
    let Some(parameters) = node.child_by_field_name("parameters") else {
        return true;
    };
    let mut cur = parameters.walk();
    parameters
        .named_children(&mut cur)
        .all(|c| c.kind() == "identifier")
}
