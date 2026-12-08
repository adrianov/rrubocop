//! Rails/HasManyOrHasOneDependent — require `:dependent` on has_many/has_one.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, named_kids, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct HasManyOrHasOneDependent;

const MSG: &str = "Specify a `:dependent` option.";

fn pairs_of<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let mut out = Vec::new();
    for arg in argument_nodes(node) {
        if arg.kind() == "hash" {
            out.extend(named_kids(arg).into_iter().filter(|p| p.kind() == "pair"));
        } else if arg.kind() == "pair" {
            out.push(arg);
        }
    }
    out
}

fn pair_key(source: &SourceFile, pair: Node<'_>) -> Option<String> {
    let key = pair.child_by_field_name("key").or_else(|| pair.named_child(0))?;
    Some(node_text(source, key).trim_start_matches(':').to_string())
}

fn has_key(source: &SourceFile, pairs: &[Node<'_>], name: &str) -> bool {
    pairs
        .iter()
        .any(|p| pair_key(source, *p).as_deref() == Some(name))
}

fn with_options_send<'a>(source: &SourceFile, block: Node<'a>) -> Option<Node<'a>> {
    let send = block.child_by_field_name("method").or_else(|| block.named_child(0))?;
    (call_method_name(source, send) == Some(b"with_options")).then_some(send)
}

fn in_with_options_dependent(source: &SourceFile, node: Node<'_>) -> bool {
    let mut p = node.parent();
    while let Some(n) = p {
        if matches!(n.kind(), "block" | "do_block") {
            if let Some(s) = with_options_send(source, n) {
                return has_key(source, &pairs_of(s), "dependent");
            }
        }
        p = n.parent();
    }
    false
}

fn skipped(source: &SourceFile, node: Node<'_>) -> bool {
    let pairs = pairs_of(node);
    has_key(source, &pairs, "dependent")
        || has_key(source, &pairs, "through")
        || has_key(source, &pairs, "writable")
        || in_with_options_dependent(source, node)
}

fn method_name<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    node.child_by_field_name("name")
        .map(|n| crate::cop::shared::node_bytes(source, n))
}

fn returns_true(node: Node<'_>) -> bool {
    node.child_by_field_name("body")
        .or_else(|| node.child_by_field_name("value"))
        .is_some_and(|b| {
            b.kind() == "true" || named_kids(b).iter().any(|c| c.kind() == "true")
        })
}

/// RuboCop skips associations on models that define `readonly?` → `true`.
fn readonly_model(source: &SourceFile, node: Node<'_>) -> bool {
    let mut p = node.parent();
    while let Some(n) = p {
        if n.kind() == "class" {
            let mut found = false;
            crate::cop::shared::for_each_descendant(n, |d| {
                if found || !matches!(d.kind(), "method" | "singleton_method") {
                    return;
                }
                if method_name(source, d) == Some(b"readonly?") && returns_true(d) {
                    found = true;
                }
            });
            return found;
        }
        p = n.parent();
    }
    false
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let method = call_method_name(source, node)?;
    if !matches!(method, b"has_many" | b"has_one") || call_receiver(node).is_some() {
        return None;
    }
    if skipped(source, node) || readonly_model(source, node) {
        return None;
    }
    Some(Hit::node(node, MSG.to_string()))
}

impl Cop for HasManyOrHasOneDependent {
    fn name(&self) -> &'static str {
        "Rails/HasManyOrHasOneDependent"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"has_many", b"has_one"]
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
    crate::cop_fixture_tests!(
        HasManyOrHasOneDependent,
        "cops/rails/has_many_or_has_one_dependent"
    );
}
