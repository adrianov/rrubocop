//! Rails/MatchRoute — specific HTTP verbs over single-`via` `match` routes.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MatchRoute;

const MSG: &str = "Use `{http_method}` instead of `match` to define a route.";
const HTTP_METHODS: [&str; 5] = ["get", "post", "put", "patch", "delete"];

fn method_name<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    std::str::from_utf8(call_method_name(source, node)?).ok()
}

/// Inside a `…routes.draw do … end` block.
fn within_routes<'a>(source: &'a SourceFile, node: Node<'a>) -> bool {
    let mut cur = node.parent();
    while let Some(n) = cur {
        if matches!(n.kind(), "do_block" | "block") {
            if let Some(call) = n.parent() {
                if method_name(source, call) == Some("draw") {
                    if let Some(recv) = call_receiver(call) {
                        if method_name(source, recv) == Some("routes") {
                            return true;
                        }
                    }
                }
            }
        }
        cur = n.parent();
    }
    false
}

/// Path argument + flattened option pairs. Tree-sitter keeps kwargs as direct
/// `pair` arguments where Parser merges them into one hash; an explicit hash
/// argument (or a leading hash path, `match 'a' => 'b'`) contributes its pairs.
fn split_args<'a>(node: Node<'a>) -> Option<(Node<'a>, Vec<Node<'a>>)> {
    let args = argument_nodes(node);
    let first = *args.first()?;
    let mut options: Vec<Node<'_>> = Vec::new();
    let start = if first.kind() == "hash" {
        collect_pairs(first, &mut options);
        1
    } else {
        0
    };
    for arg in &args[start..] {
        collect_pairs(*arg, &mut options);
    }
    Some((first, options))
}

fn collect_pairs<'a>(node: Node<'a>, out: &mut Vec<Node<'a>>) {
    if node.kind() == "pair" {
        out.push(node);
    } else if node.kind() == "hash" {
        let mut cur = node.walk();
        out.extend(node.children(&mut cur).filter(|c| c.kind() == "pair"));
    }
}

fn scalar_value<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    match node.kind() {
        "simple_symbol" => std::str::from_utf8(node_bytes(source, node).strip_prefix(b":")?).ok(),
        "string" => string_content(source, node),
        _ => None,
    }
}

fn string_content<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| c.kind() == "string_content")
        .and_then(|c| std::str::from_utf8(node_bytes(source, c)).ok())
}

fn via_pair<'a>(source: &'a SourceFile, options: &[Node<'a>]) -> Option<Node<'a>> {
    options.iter().copied().find(|p| {
        p.child_by_field_name("key")
            .is_some_and(|k| node_bytes(source, k) == b"via")
    })
}

/// Extracted `via` methods; `["get"]` when absent, `[]` when non-literal.
fn extract_via<'a>(source: &'a SourceFile, options: &[Node<'a>]) -> Vec<&'a str> {
    let Some(pair) = via_pair(source, options) else {
        return vec!["get"];
    };
    let Some(value) = pair.child_by_field_name("value") else {
        return vec![];
    };
    via_values(source, value)
}

/// Scalar or list form of the `via:` value, `[]` when non-literal.
fn via_values<'a>(source: &'a SourceFile, value: Node<'a>) -> Vec<&'a str> {
    if matches!(value.kind(), "array" | "string_array" | "symbol_array") {
        let mut cur = value.walk();
        return value
            .children(&mut cur)
            .filter(|c| c.is_named())
            .filter_map(|el| scalar_value(source, el))
            .collect();
    }
    scalar_value(source, value).map(|v| vec![v]).unwrap_or_default()
}

fn replacement(source: &SourceFile, path: Node<'_>, options: &[Node<'_>], method: &str) -> String {
    let via = via_pair(source, options).map(|v| v.id());
    let rest: Vec<String> = options
        .iter()
        .filter(|p| via != Some(p.id()))
        .map(|p| node_text(source, *p))
        .collect();
    let path_text = node_text(source, path);
    if rest.is_empty() {
        format!("{method} {path_text}")
    } else {
        format!("{method} {path_text}, {}", rest.join(", "))
    }
}

/// Rewrite hit turning `match "path", via: :get` into `get "path"`.
fn method_hit(
    source: &SourceFile,
    node: Node<'_>,
    path: Node<'_>,
    options: &[Node<'_>],
    method: &str,
) -> Hit {
    let msg = MSG.replace("{http_method}", method);
    let repl = replacement(source, path, options, method);
    Hit::node(node, msg).edit(node.start_byte(), node.end_byte(), repl)
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit> {
    if call_method_name(source, node) != Some(b"match") || call_receiver(node).is_some() {
        return None;
    }
    if !within_routes(source, node) {
        return None;
    }
    let (path, options) = split_args(node)?;
    let method = single_http_method(source, &options)?;
    Some(method_hit(source, node, path, &options, method))
}

/// The one `via:` method, when it is a single known HTTP verb.
fn single_http_method<'a>(source: &'a SourceFile, options: &[Node<'a>]) -> Option<&'a str> {
    let via = extract_via(source, options);
    if via.len() != 1 {
        return None;
    }
    HTTP_METHODS.iter().find(|m| **m == via[0]).copied()
}

impl Cop for MatchRoute {
    fn name(&self) -> &'static str {
        "Rails/MatchRoute"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/config/routes.rb", "**/config/routes/**/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"match"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MatchRoute, "cops/rails/match_route");
}
