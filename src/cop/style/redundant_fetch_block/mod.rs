//! Style/RedundantFetchBlock — `hash.fetch(key) { value }` → `hash.fetch(key, value)`.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_fetch_block.rb

mod literals;

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, node_bytes, node_text, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use literals::frozen_string_literals_enabled;

pub struct RedundantFetchBlock;

fn msg(good: &str, bad: &str) -> String {
    format!("Use `{good}` instead of `{bad}`.")
}

/// Single value of the block body: nil / basic literal / constant / absent.
enum DefaultValue<'a> {
    Absent,
    Node(Node<'a>),
}

/// (has_parameters, body) for `block` (`{ … }`) and `do_block` (`do … end`).
fn block_parts<'a>(block: Node<'a>) -> (bool, Option<Node<'a>>) {
    let mut has_params = false;
    let mut body = None;
    let mut cur = block.walk();
    for c in block.named_children(&mut cur) {
        match c.kind() {
            "block_parameters" => has_params = true,
            // `{}` blocks wrap the body in `block_body`; `do…end` blocks use
            // `body_statement` for the single-statement form.
            "block_body" | "body_statement" => body = Some(c),
            _ => {}
        }
    }
    (has_params, body)
}

fn body_value<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<DefaultValue<'a>> {
    let (_, body) = block_parts(block);
    let Some(body) = body else {
        return Some(DefaultValue::Absent);
    };
    let stmts: Vec<_> = named_stmts(body);
    let [only] = stmts.as_slice() else {
        if stmts.is_empty() {
            return Some(DefaultValue::Absent); // `fetch(:k) {}`
        }
        return None;
    };
    if is_basic_literal(source, *only) {
        Some(DefaultValue::Node(*only))
    } else {
        None
    }
}

fn named_stmts(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .collect()
}

fn is_basic_literal(_source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "true" | "false" | "nil" | "integer" | "float" | "simple_symbol" | "complex"
        | "rational" => true,
        "string" => {
            // :str, not :dstr — no interpolation inside.
            !has_descendant_kind(node, "interpolation")
        }
        "constant" | "scope_resolution" => true,
        _ => false,
    }
}

fn has_descendant_kind(node: Node<'_>, kind: &str) -> bool {
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if child.kind() == kind || has_descendant_kind(child, kind) {
            return true;
        }
    }
    false
}

fn rails_cache(source: &SourceFile, receiver: Option<Node<'_>>) -> bool {
    let Some(recv) = receiver else {
        return false;
    };
    if recv.kind() != "call" {
        return false;
    }
    let mut cur = recv.walk();
    let plain = recv.children(&mut cur).any(|c| !c.is_named() && c.kind() == ".");
    let const_recv = call_receiver(recv)
        .map(|r| node_bytes(source, r) == b"Rails")
        .unwrap_or(false);
    const_recv && plain && call_method_name(source, recv) == Some(b"cache")
}


struct Candidate<'a> {
    fetch_selector: Node<'a>,
    key: Node<'a>,
    default: DefaultValue<'a>,
    block_end: usize,
}

fn detect<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<Candidate<'a>> {
    let (has_params, _) = block_parts(block);
    if has_params {
        return None; // `(args)` must be empty
    }
    let call = block.parent()?;
    if call_method_name(source, call) != Some(b"fetch") {
        return None;
    }
    let args = argument_nodes(call);
    let [key, ..] = args.as_slice() else {
        return None;
    };
    let default = body_value(source, block)?;
    Some(Candidate {
        fetch_selector: call.child_by_field_name("method")?,
        key: *key,
        default,
        block_end: block.end_byte(),
    })
}

impl Cop for RedundantFetchBlock {
    fn name(&self) -> &'static str {
        "Style/RedundantFetchBlock"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        block: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(cand) = detect(source, block) else {
            return;
        };
        if skip_offense(source, block, &cand, config) {
            return;
        }
        let texts = render_texts(source, &cand);
        let start = cand.fetch_selector.start_byte();
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, msg(&texts.good, &texts.bad));
        diag.highlight_length = block_end_len(source, start, cand.block_end);
        if push_replace(&mut corrections, start, cand.block_end, texts.good, self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

struct Texts {
    good: String,
    bad: String,
}

/// Defaults from const bodies (unless `SafeForConstants`) or plain strings
/// (without `# frozen_string_literal: true`) keep their block form.
fn skip_offense(
    source: &SourceFile,
    block: Node<'_>,
    cand: &Candidate<'_>,
    config: &CopConfig,
) -> bool {
    if default_is_guarded(source, cand, config.get_bool("SafeForConstants", false)) {
        return true;
    }
    rails_cache(source, call_receiver(block.parent().unwrap()))
}

fn default_is_guarded(source: &SourceFile, cand: &Candidate<'_>, safe_for_constants: bool) -> bool {
    let DefaultValue::Node(body) = cand.default else {
        return false;
    };
    is_const_kind(body) && !safe_for_constants
        || (body.kind() == "string" && !frozen_string_literals_enabled(source))
}

fn is_const_kind(body: Node<'_>) -> bool {
    matches!(body.kind(), "constant" | "scope_resolution")
}

fn render_texts(source: &SourceFile, cand: &Candidate<'_>) -> Texts {
    let default_value = default_text(source, cand);
    let key = node_text(source, cand.key);
    let bad = match cand.default {
        DefaultValue::Node(_) => format!("fetch({key}) {{ {default_value} }}"),
        DefaultValue::Absent => format!("fetch({key}) {{}}"),
    };
    Texts {
        good: format!("fetch({key}, {default_value})"),
        bad,
    }
}

fn default_text(source: &SourceFile, cand: &Candidate<'_>) -> String {
    match cand.default {
        DefaultValue::Node(body) => node_text(source, body),
        DefaultValue::Absent => "nil".to_string(),
    }
}

fn block_end_len(source: &SourceFile, start: usize, end: usize) -> usize {
    let bytes = &source.as_bytes()[start..end];
    String::from_utf8_lossy(bytes.split(|&b| b == b'\n').next().unwrap_or(bytes))
        .chars()
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantFetchBlock, "cops/style/redundant_fetch_block");
}
