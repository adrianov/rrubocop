//! Rails/RenderInline — prefer a template over `render inline:`.
//!
//! Reference: rubocop-rails 2.32.0 Rails/RenderInline.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RenderInline;

const MSG: &str = "Prefer using a template over inline rendering.";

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

fn hash_pairs<'a>(hash: Node<'a>) -> Vec<Node<'a>> {
    let mut cur = hash.walk();
    hash.named_children(&mut cur)
        .filter(|c| c.kind() == "pair")
        .collect()
}

/// Option pairs of a `render` call: bare trailing pairs and/or an explicit hash.
fn option_pairs(node: Node<'_>) -> Vec<Node<'_>> {
    let mut out = Vec::new();
    for arg in argument_nodes(node) {
        match arg.kind() {
            "pair" => out.push(arg),
            "hash" => out.extend(hash_pairs(arg)),
            _ => {}
        }
    }
    out
}

/// `hash_key_symbol` key (`inline:`): wrapped symbol or bare keyword text.
fn hash_key_symbol_is_inline(source: &SourceFile, key: Node<'_>) -> bool {
    let mut cur = key.walk();
    let kids: Vec<Node<'_>> = key.named_children(&mut cur).collect();
    if kids.len() == 1 && matches!(kids[0].kind(), "simple_symbol" | "symbol") {
        node_bytes(source, kids[0]) == b":inline"
    } else if kids.is_empty() {
        node_bytes(source, key) == b"inline"
    } else {
        false
    }
}

/// Pair key `:inline` / `"inline"`.
fn pair_key_is_inline(source: &SourceFile, pair: Node<'_>) -> bool {
    let Some(key) = pair.child_by_field_name("key") else {
        return false;
    };
    match key.kind() {
        "simple_symbol" | "symbol" => node_bytes(source, key) == b":inline",
        "hash_key_symbol" => hash_key_symbol_is_inline(source, key),
        "string" => literal_string_bytes(source, key).as_deref() == Some(b"inline"),
        _ => false,
    }
}

/// The inline pair must be the first option (RuboCop: `(hash <(pair ...) ...>)`).
fn inline_is_first_pair(source: &SourceFile, node: Node<'_>) -> bool {
    option_pairs(node)
        .first()
        .is_some_and(|p| pair_key_is_inline(source, *p))
}

fn check_render(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if !inline_is_first_pair(source, node) {
        return;
    }
    let (line, column) = source.offset_to_line_col(node.start_byte());
    diagnostics.push(cop.diagnostic(source, line, column, MSG.to_string()));
}

impl Cop for RenderInline {
    fn name(&self) -> &'static str {
        "Rails/RenderInline"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"render"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        check_render(self, source, node, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RenderInline, "cops/rails/render_inline");
}
