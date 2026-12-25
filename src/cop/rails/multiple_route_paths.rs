//! Rails/MultipleRoutePaths — one path per route; multi-path mapping is deprecated.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MultipleRoutePaths;

const MSG: &str = "Use separate routes instead of combining multiple route paths in a single route.";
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

fn is_http_verb(source: &SourceFile, node: Node<'_>) -> bool {
    call_receiver(node).is_none()
        && method_name(source, node)
            .map(|m| HTTP_METHODS.contains(&m))
            .unwrap_or(false)
}

/// Route path arguments: everything except option pairs/hashes and arrays.
fn route_paths<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let args_node = match node.child_by_field_name("arguments") {
        Some(args) => args,
        None => return Vec::new(),
    };
    let mut cur = args_node.walk();
    args_node
        .children(&mut cur)
        .filter(|c| c.is_named())
        .filter(|c| !matches!(c.kind(), "array" | "hash" | "pair"))
        .collect()
}

/// A repeated http-verb call listing several paths inside `routes.draw`.
fn multi_path_verb_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(String, Vec<Node<'a>>)> {
    if !is_http_verb(source, node) || !within_routes(source, node) {
        return None;
    }
    let paths = route_paths(node);
    if paths.len() < 2 {
        return None;
    }
    let verb = method_name(source, node)?.to_string();
    Some((verb, paths))
}

/// One `verb path rest` line per route path, joined with the original indent.
fn joined_replacement(
    source: &SourceFile,
    paths: &[Node<'_>],
    verb: &str,
    rest: &str,
    indent: &str,
) -> String {
    paths
        .iter()
        .map(|p| format!("{verb} {}{rest}", node_text(source, *p)))
        .collect::<Vec<_>>()
        .join(&format!("\n{indent}"))
}

/// Trailing source text after the last route path.
fn tail_text<'a>(source: &'a SourceFile, paths: &[Node<'a>], node: Node<'_>) -> Option<String> {
    Some(source_text(
        source,
        paths.last()?.end_byte(),
        node.end_byte(),
    ))
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit> {
    let (verb, paths) = multi_path_verb_call(source, node)?;
    let rest = tail_text(source, &paths, node)?;
    let (_, col) = source.offset_to_line_col(node.start_byte());
    let repl = joined_replacement(source, &paths, &verb, &rest, &" ".repeat(col));
    Some(
        Hit::node(node, MSG.to_string())
            .edit(node.start_byte(), node.end_byte(), repl),
    )
}

fn source_text(source: &SourceFile, start: usize, end: usize) -> String {
    String::from_utf8_lossy(&source.as_bytes()[start..end]).into_owned()
}

impl Cop for MultipleRoutePaths {
    fn name(&self) -> &'static str {
        "Rails/MultipleRoutePaths"
    }

    fn default_severity(&self) -> crate::diagnostic::Severity {
        crate::diagnostic::Severity::Warning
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
        &[b"get", b"post", b"put", b"patch", b"delete"]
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
    crate::cop_fixture_tests!(MultipleRoutePaths, "cops/rails/multiple_route_paths");
}
