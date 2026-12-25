//! Rails/EnvLocal — `Rails.env.local?` over `development? || test?`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver, is_const_named, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EnvLocal;

const MSG: &str = "Use `Rails.env.local?` instead.";
const MSG_NEGATED: &str = "Use `!Rails.env.local?` instead.";
const LOCAL_ENVIRONMENTS: [&str; 2] = ["development?", "test?"];

fn rails_const(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "constant" => {
            is_const_named(source, node, b"Rails")
                && node.parent().map(|p| p.kind() != "scope_resolution").unwrap_or(true)
        }
        "scope_resolution" => {
            // `::Rails` — cbase-rooted scope resolution with name Rails.
            let mut cur = node.walk();
            let kids: Vec<Node<'_>> = node.children(&mut cur).collect();
            kids.len() == 2
                && kids[0].kind() == "::"
                && is_const_named(source, kids[1], b"Rails")
        }
        _ => false,
    }
}

/// `Rails.env.development?` → Some("development?"); any other shape → None.
fn rails_env_predicate(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let method = call_method_name(source, node)?;
    if !LOCAL_ENVIRONMENTS.iter().any(|m| m.as_bytes() == method) {
        return None;
    }
    let env_call = call_receiver(node)?;
    if call_method_name(source, env_call) != Some(b"env") {
        return None;
    }
    let rails = call_receiver(env_call)?;
    rails_const(source, rails).then(|| String::from_utf8_lossy(method).into_owned())
}

fn negated_predicate(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let operand = node.child_by_field_name("operand")?;
    let operator = node.child_by_field_name("operator")?;
    if node_bytes(source, operator) != b"!" {
        return None;
    }
    rails_env_predicate(source, operand)
}

fn is_local_pair(methods: &[String; 2]) -> bool {
    let mut sorted = methods.clone();
    sorted.sort();
    sorted == LOCAL_ENVIRONMENTS.map(str::to_string)
}

fn binary_sides<'a>(node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    Some((
        node.child_by_field_name("left")?,
        node.child_by_field_name("right")?,
    ))
}

fn operator_bytes<'a>(source: &'a SourceFile, node: Node<'a>) -> &'a [u8] {
    node.child_by_field_name("operator")
        .map(|op| node_bytes(source, op))
        .unwrap_or(b"")
}

fn or_offense(source: &SourceFile, node: Node<'_>, left: Node<'_>, right: Node<'_>) -> Option<Hit> {
    let methods = [
        rails_env_predicate(source, left)?,
        rails_env_predicate(source, right)?,
    ];
    if !is_local_pair(&methods) {
        return None;
    }
    Some(
        Hit::node(node, MSG.to_string())
            .edit(node.start_byte(), node.end_byte(), "Rails.env.local?"),
    )
}

fn and_offense(source: &SourceFile, node: Node<'_>, left: Node<'_>, right: Node<'_>) -> Option<Hit> {
    let methods = [
        negated_predicate(source, left)?,
        negated_predicate(source, right)?,
    ];
    if !is_local_pair(&methods) {
        return None;
    }
    Some(
        Hit::node(node, MSG_NEGATED.to_string())
            .edit(node.start_byte(), node.end_byte(), "!Rails.env.local?"),
    )
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let (left, right) = binary_sides(node)?;
    match operator_bytes(source, node) {
        b"||" | b"or" => or_offense(source, node, left, right),
        b"&&" | b"and" => and_offense(source, node, left, right),
        _ => None,
    }
}

impl Cop for EnvLocal {
    fn name(&self) -> &'static str {
        "Rails/EnvLocal"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary"]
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
    crate::cop_fixture_tests!(EnvLocal, "cops/rails/env_local");
}
