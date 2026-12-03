use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) fn method_name<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    node.child_by_field_name("name")
        .map(|n| node_bytes(source, n))
}

pub(super) fn unwrap_body(body: Node<'_>) -> Node<'_> {
    if matches!(body.kind(), "begin" | "body_statement") {
        let mut cur = body.walk();
        body.named_children(&mut cur).next().unwrap_or(body)
    } else {
        body
    }
}

pub(super) fn names_match(method: &[u8], ivar: &[u8]) -> bool {
    if !ivar.starts_with(b"@") {
        return false;
    }
    let base = if method.ends_with(b"=") || method.ends_with(b"?") {
        &method[..method.len() - 1]
    } else {
        method
    };
    base == &ivar[1..]
}

pub(super) fn trivial_writer(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    if node.kind() != "method" {
        return false;
    }
    let Some(name) = method_name(source, node) else {
        return false;
    };
    if !name.ends_with(b"=") {
        return false;
    }
    let Some(params) = node.child_by_field_name("parameters") else {
        return false;
    };
    let Some(body) = node.child_by_field_name("body") else {
        return false;
    };
    assign_matches(source, unwrap_body(body), params, name, config)
}

fn assign_matches(
    source: &SourceFile,
    stmt: Node<'_>,
    params: Node<'_>,
    name: &[u8],
    config: &CopConfig,
) -> bool {
    if stmt.kind() != "assignment" {
        return false;
    }
    let Some(left) = stmt.child_by_field_name("left") else {
        return false;
    };
    let Some(right) = stmt.child_by_field_name("right") else {
        return false;
    };
    left.kind() == "instance_variable"
        && writer_rhs_is_arg(source, right, params)
        && (!config.get_bool("ExactNameMatch", true)
            || names_match(name, node_bytes(source, left)))
}

fn writer_rhs_is_arg(source: &SourceFile, rhs: Node<'_>, params: Node<'_>) -> bool {
    if rhs.kind() != "identifier" {
        return false;
    }
    let mut cur = params.walk();
    let Some(first) = params.named_children(&mut cur).next() else {
        return false;
    };
    let arg = if first.kind() == "identifier" {
        first
    } else {
        first
            .child_by_field_name("name")
            .or_else(|| {
                let mut c = first.walk();
                first.named_children(&mut c).next()
            })
            .unwrap_or(first)
    };
    node_bytes(source, rhs) == node_bytes(source, arg)
}
