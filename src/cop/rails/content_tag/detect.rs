//! Rails/ContentTag — prefer `tag.p` over legacy `tag(:p)`.

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ContentTag;

fn rails_ok(config: &CopConfig) -> bool {
    config.get_f64("TargetRailsVersion", 5.1) >= 5.1
}

fn tag_name(source: &SourceFile, arg: Node<'_>) -> Option<String> {
    match arg.kind() {
        "simple_symbol" => Some(
            node_text(source, arg)
                .trim_start_matches(':')
                .to_string(),
        ),
        "string" => {
            let mut cur = arg.walk();
            arg.named_children(&mut cur)
                .find(|n| n.kind() == "string_content")
                .map(|c| node_text(source, c))
        }
        _ => None,
    }
}

fn allowed_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return true;
    };
    if !(first.is_ascii_alphabetic() || first == '-') {
        return true;
    }
    !chars.all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn allowed_argument(source: &SourceFile, arg: Node<'_>) -> bool {
    match arg.kind() {
        "identifier" | "instance_variable" | "class_variable" | "global_variable"
        | "call" | "command" | "command_call" | "constant" | "scope_resolution"
        | "splat_argument" => true,
        "simple_symbol" | "string" => tag_name(source, arg).is_some_and(|n| allowed_name(&n)),
        _ => tag_name(source, arg).is_none(),
    }
}

fn underscore(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c == '-' {
            out.push('_');
        } else if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn tag_call(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"tag") && call_receiver(node).is_none()
}

fn replacement(source: &SourceFile, preferred: &str, args: &[Node<'_>]) -> String {
    let rest: Vec<_> = args
        .iter()
        .skip(1)
        .map(|a| node_text(source, *a))
        .collect();
    if rest.is_empty() {
        format!("tag.{preferred}")
    } else {
        format!("tag.{preferred}({})", rest.join(", "))
    }
}

fn first_tag_arg<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Vec<Node<'a>>)> {
    let args = argument_nodes(node);
    if args.len() >= 3 {
        return None;
    }
    let first = args.first().copied()?;
    if allowed_argument(source, first) {
        return None;
    }
    Some((first, args))
}

fn build_hit(source: &SourceFile, node: Node<'_>, preferred: &str, current: &str, args: &[Node<'_>]) -> Hit {
    Hit::node(
        node,
        format!("Use `tag.{preferred}` instead of `tag({current})`."),
    )
    .edit(
        method_node(node).unwrap_or(node).start_byte(),
        node.end_byte(),
        replacement(source, preferred, args),
    )
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    if !rails_ok(config) || !tag_call(source, node) {
        return None;
    }
    let (first, args) = first_tag_arg(source, node)?;
    Some(build_hit(
        source,
        node,
        &underscore(&tag_name(source, first)?),
        &node_text(source, first),
        &args,
    ))
}

impl Cop for ContentTag {
    fn name(&self) -> &'static str {
        "Rails/ContentTag"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"tag"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node, config),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ContentTag, "cops/rails/content_tag");
}
