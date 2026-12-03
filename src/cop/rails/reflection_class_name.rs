//! Rails/ReflectionClassName — `class_name:` must be a string/symbol.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, named_kids, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ReflectionClassName;

const MSG: &str = "Use a string value for `class_name`.";

fn pair_key_is_class_name(source: &SourceFile, pair: Node<'_>) -> bool {
    pair.child_by_field_name("key")
        .or_else(|| pair.named_child(0))
        .is_some_and(|key| {
            matches!(key.kind(), "hash_key_symbol" | "simple_symbol")
                && node_text(source, key).trim_start_matches(':') == "class_name"
        })
}

fn allowed_value(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "string" | "simple_symbol" | "symbol" | "heredoc_beginning"
    )
}

fn const_or_name(source: &SourceFile, val: Node<'_>) -> Option<String> {
    match val.kind() {
        "constant" | "scope_resolution" => Some(format!("{:?}", node_text(source, val))),
        "call" | "command" => {
            let method = call_method_name(source, val)?;
            if !matches!(method, b"name" | b"to_s") {
                return None;
            }
            let recv = call_receiver(val)?;
            matches!(recv.kind(), "constant" | "scope_resolution")
                .then(|| format!("{:?}", node_text(source, recv)))
        }
        _ => None,
    }
}

fn find_class_name_pair<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    for arg in argument_nodes(node) {
        if arg.kind() == "hash" {
            for pair in named_kids(arg) {
                if pair.kind() == "pair" && pair_key_is_class_name(source, pair) {
                    return Some(pair);
                }
            }
        } else if arg.kind() == "pair" && pair_key_is_class_name(source, arg) {
            return Some(arg);
        }
    }
    None
}

fn skip_value(_source: &SourceFile, val: Node<'_>) -> bool {
    if allowed_value(val) || val.kind() == "identifier" {
        return true;
    }
    matches!(val.kind(), "call" | "command")
        && call_receiver(val)
            .is_some_and(|r| !matches!(r.kind(), "constant" | "scope_resolution"))
}

fn association_call(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(
        call_method_name(source, node),
        Some(b"has_many" | b"has_one" | b"belongs_to")
    ) && call_receiver(node).is_none()
}

fn pair_value(pair: Node<'_>) -> Option<Node<'_>> {
    pair.child_by_field_name("value")
        .or_else(|| pair.named_child(1))
}

fn hit_for_pair(source: &SourceFile, pair: Node<'_>) -> Option<Hit> {
    let val = pair_value(pair)?;
    if skip_value(source, val) {
        return None;
    }
    let mut hit = Hit::node(pair, MSG.to_string());
    if let Some(repl) = const_or_name(source, val) {
        hit = hit.edit(val.start_byte(), val.end_byte(), repl);
    }
    Some(hit)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if !association_call(source, node) {
        return None;
    }
    hit_for_pair(source, find_class_name_pair(source, node)?)
}

impl Cop for ReflectionClassName {
    fn name(&self) -> &'static str {
        "Rails/ReflectionClassName"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"has_many", b"has_one", b"belongs_to"]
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
    crate::cop_fixture_tests!(ReflectionClassName, "cops/rails/reflection_class_name");
}
