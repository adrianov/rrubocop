//! Rails/RootPublicPath — favor `Rails.public_path` over `Rails.root` with
//! `'public'`.
//!
//! Reference: rubocop-rails 2.32.0 Rails/RootPublicPath.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, is_const_named, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RootPublicPath;

const MSG: &str = "Use `Rails.public_path`.";

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

/// Bytes of a literal string node (`None` when interpolated/special parts exist).
fn literal_string_bytes<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Vec<u8>> {
    let mut cur = node.walk();
    let kids: Vec<Node<'_>> = node.named_children(&mut cur).collect();
    if !kids.iter().all(|c| c.kind() == "string_content") {
        return None;
    }
    let mut out = Vec::new();
    for kid in kids {
        out.extend_from_slice(node_bytes(source, kid));
    }
    Some(out)
}

/// `/\Apublic(\/|\z)/`
fn public_path_prefix(content: &[u8]) -> bool {
    if !content.starts_with(b"public") {
        return false;
    }
    match content.get(6) {
        None => true,
        Some(&b'/') => true,
        _ => false,
    }
}

/// `Rails.root` receiver chain: `(send (const {nil? cbase} :Rails) :root)`.
fn rails_root_call<'a>(source: &'a SourceFile, recv: Node<'a>) -> Option<Node<'a>> {
    if !is_call_kind(recv.kind()) || call_method_name(source, recv) != Some(b"root") {
        return None;
    }
    let rails = call_receiver(recv)?;
    if !is_const_named(source, rails, b"Rails") {
        return None;
    }
    Some(rails)
}

/// `(send (send $(const {nil? cbase} :Rails) :root) :join (str public_path?) $...)`
fn rails_root_join_public<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Vec<u8>, Vec<Node<'a>>)> {
    if call_method_name(source, node) != Some(b"join") {
        return None;
    }
    let rails = rails_root_call(source, call_receiver(node)?)?;
    let args = argument_nodes(node);
    let first = args.first()?;
    let content = literal_string_bytes(source, *first)?;
    if !public_path_prefix(&content) {
        return None;
    }
    Some((rails, content, args[1..].to_vec()))
}

/// `public` prefix without the path part: `public/` leaves the rest, `public` leaves ``.
fn content_after_public(content: &[u8]) -> &[u8] {
    if content.get(6) == Some(&b'/') {
        &content[7..]
    } else {
        &content[6..]
    }
}

/// Quoted argument list for the replacement `public_path` call.
fn public_path_args(source: &SourceFile, rest: &[u8], other_args: &[Node<'_>]) -> Vec<String> {
    let first_args = String::from_utf8_lossy(rest).into_owned();
    let mut args: Vec<String> = Vec::new();
    if !first_args.is_empty() {
        args.push(format!("'{first_args}'"));
    }
    for arg in other_args {
        args.push(node_text(source, *arg));
    }
    args
}

/// `Rails.public_path` (or `.join(...)`) replacement text.
fn public_path_replacement(
    source: &SourceFile,
    rails: Node<'_>,
    rest: &[u8],
    other_args: &[Node<'_>],
) -> String {
    let args = public_path_args(source, rest, other_args);
    let rails_source = node_text(source, rails);
    let mut replacement = format!("{rails_source}.public_path");
    if !args.is_empty() {
        replacement += &format!(".join({})", args.join(", "));
    }
    replacement
}

fn check_call(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some((rails, content, other_args)) = rails_root_join_public(source, node) else {
        return;
    };
    // gsub(/\Apublic(\/|\z)/, '') — drop `public` plus a following slash.
    let replacement =
        public_path_replacement(source, rails, content_after_public(&content), &other_args);
    let mut hit = Hit::new(node.start_byte(), node.end_byte(), MSG.to_string());
    hit.edits
        .push((node.start_byte(), node.end_byte(), replacement));
    emit_opt(cop, source, Some(hit), diagnostics, corrections);
}

impl Cop for RootPublicPath {
    fn name(&self) -> &'static str {
        "Rails/RootPublicPath"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"join"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_call(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RootPublicPath, "cops/rails/root_public_path");
}
