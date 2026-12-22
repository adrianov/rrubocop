//! Match `expect(response.status).to eq(200)` and skip local `response` vars.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, node_text};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) struct Hit<'a> {
    pub runner: &'a [u8],
    pub status_call: Node<'a>,
    pub response: Node<'a>,
    pub matcher: Node<'a>,
    pub status: String,
}

fn response_methods(config: &CopConfig) -> Vec<String> {
    config
        .options
        .get("ResponseMethods")
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_else(|| vec!["response".into(), "last_response".into()])
}

fn unquote(raw: String) -> Option<String> {
    raw.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| raw.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .map(str::to_string)
}

fn numeric_status(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let text = match node.kind() {
        "integer" => node_text(source, node),
        "string" => unquote(node_text(source, node))?,
        _ => return None,
    };
    (!text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())).then_some(text)
}

fn status_call<'a>(
    source: &SourceFile,
    expect_arg: Node<'a>,
    methods: &[String],
) -> Option<(Node<'a>, Node<'a>)> {
    if !matches!(expect_arg.kind(), "call" | "command") {
        return None;
    }
    let method = call_method_name(source, expect_arg)?;
    if method != b"status" && method != b"code" {
        return None;
    }
    let recv = call_receiver(expect_arg)?;
    if recv.kind() != "identifier" || local_name(source, recv) {
        return None;
    }
    let name = node_bytes(source, recv);
    methods
        .iter()
        .any(|m| m.as_bytes() == name)
        .then_some((expect_arg, recv))
}

fn local_name(source: &SourceFile, ident: Node<'_>) -> bool {
    let name = node_bytes(source, ident);
    let mut p = ident.parent();
    while let Some(scope) = p {
        if matches!(
            scope.kind(),
            "method" | "singleton_method" | "block" | "do_block" | "lambda" | "program"
        ) && scope_binds(source, scope, name)
        {
            return true;
        }
        p = scope.parent();
    }
    false
}

fn scope_binds(source: &SourceFile, scope: Node<'_>, name: &[u8]) -> bool {
    params_bind(source, scope, name) || assigns_name(source, scope, name)
}

fn assigns_name(source: &SourceFile, scope: Node<'_>, name: &[u8]) -> bool {
    let mut found = false;
    walk_scope(scope, scope, &mut |n| {
        if n.kind() == "assignment" {
            if let Some(left) = n.child_by_field_name("left") {
                found |= left.kind() == "identifier" && node_bytes(source, left) == name;
            }
        }
    });
    found
}

fn params_bind(source: &SourceFile, scope: Node<'_>, name: &[u8]) -> bool {
    let Some(params) = scope.child_by_field_name("parameters") else {
        return false;
    };
    let mut cur = params.walk();
    params
        .named_children(&mut cur)
        .any(|c| c.kind() == "identifier" && node_bytes(source, c) == name)
}

fn walk_scope(scope: Node<'_>, node: Node<'_>, f: &mut impl FnMut(Node<'_>)) {
    if node.id() != scope.id()
        && matches!(
            node.kind(),
            "method" | "singleton_method" | "block" | "do_block" | "lambda" | "class" | "module"
        )
    {
        return;
    }
    f(node);
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        walk_scope(scope, child, f);
    }
}

fn matcher_status<'a>(source: &SourceFile, matcher: Node<'a>) -> Option<(Node<'a>, String)> {
    let name = call_method_name(source, matcher)?;
    if !matches!(name, b"be" | b"eq" | b"eql" | b"equal") {
        return None;
    }
    let arg = argument_nodes(matcher).into_iter().next()?;
    Some((matcher, numeric_status(source, arg)?))
}

fn expect_status<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<(Node<'a>, Node<'a>)> {
    let expect = call_receiver(node)?;
    if call_receiver(expect).is_some() || call_method_name(source, expect) != Some(b"expect") {
        return None;
    }
    let expect_arg = argument_nodes(expect).into_iter().next()?;
    status_call(source, expect_arg, &response_methods(config))
}

pub(super) fn match_offense<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<Hit<'a>> {
    let runner = call_method_name(source, node)?;
    matches!(runner, b"to" | b"to_not" | b"not_to").then_some(())?;
    let (status_call, response) = expect_status(source, node, config)?;
    let matcher = argument_nodes(node).into_iter().next()?;
    let (matcher, status) = matcher_status(source, matcher)?;
    Some(Hit {
        runner,
        status_call,
        response,
        matcher,
        status,
    })
}
