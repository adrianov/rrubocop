//! Style/BlockDelimiters — braces vs `do`/`end` by line count.
//!
//! Implements default `EnforcedStyle: line_count_based` (plus
//! `BracesRequiredMethods` / `AllowedMethods`). Other styles skipped.

use tree_sitter::Node;

use crate::cop::shared::call_method_name;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct BlockDelimiters;

impl Cop for BlockDelimiters {
    fn name(&self) -> &'static str {
        "Style/BlockDelimiters"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if config.get_str("EnforcedStyle", "line_count_based") != "line_count_based" {
            return;
        }
        let Some(msg) = offense_msg(source, node, config) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(
            block_begin(node).unwrap_or(node).start_byte(),
        );
        diagnostics.push(self.diagnostic(source, line, col, msg));
    }
}

/// RuboCop does not flag multi-line `{...}` when the block result is chained
/// (e.g. `change { ... }.from(nil)`), because `do`/`end` would break the chain.
fn block_chained(block: Node<'_>) -> bool {
    let Some(call) = block.parent().filter(|p| matches!(p.kind(), "call" | "command")) else {
        return false;
    };
    call.parent().is_some_and(|p| {
        matches!(p.kind(), "call" | "command" | "command_call")
            && crate::cop::shared::call_receiver(p).is_some_and(|r| r.id() == call.id())
    })
}

fn offense_msg(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<String> {
    if ignored_arg_block(node) || block_chained(node) {
        return None;
    }
    let method = block_method(source, node);
    if method.is_some_and(|m| allowed_method(config, m)) {
        return None;
    }
    if let Some(m) = method.filter(|m| braces_required(config, m)) {
        if node.kind() == "do_block" {
            return Some(format!(
                "Brace delimiters `{{...}}` required for '{}' method.",
                String::from_utf8_lossy(m)
            ));
        }
        return None;
    }
    line_count_msg(node)
}

fn line_count_msg(node: Node<'_>) -> Option<String> {
    let braces = node.kind() == "block";
    let multi = node.start_position().row != node.end_position().row;
    match (multi, braces) {
        (true, true) => Some("Avoid using `{...}` for multi-line blocks.".into()),
        (false, false) => Some("Prefer `{...}` over `do...end` for single-line blocks.".into()),
        _ => None,
    }
}

fn block_begin(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| matches!(c.kind(), "{" | "do"))
}

fn block_method<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<&'a [u8]> {
    let parent = block.parent()?;
    // `->(x) { ... }` — brace lambda; RuboCop does not force do/end.
    if parent.kind() == "lambda" {
        return Some(b"lambda");
    }
    if !matches!(parent.kind(), "call" | "command" | "command_call") {
        return None;
    }
    call_method_name(source, parent)
}

fn ignored_arg_block(block: Node<'_>) -> bool {
    let Some(call) = enclosing_arg_call(block) else {
        return false;
    };
    let Some(args) = call.child_by_field_name("arguments") else {
        return false;
    };
    !args_parenthesized(args) && contains_node(args, block)
}

fn enclosing_arg_call(block: Node<'_>) -> Option<Node<'_>> {
    // Skip the call that owns this trailing block; look for an outer call whose
    // unparenthesized args contain that call (RuboCop get_blocks / hash kwargs).
    let owner = block
        .parent()
        .filter(|p| matches!(p.kind(), "call" | "command" | "command_call"))?;
    let mut cur = owner.parent()?;
    loop {
        if matches!(cur.kind(), "call" | "command" | "command_call") {
            return Some(cur);
        }
        cur = cur.parent()?;
    }
}

fn args_parenthesized(args: Node<'_>) -> bool {
    let mut cur = args.walk();
    args.children(&mut cur).any(|c| c.kind() == "(")
}

fn contains_node(hay: Node<'_>, needle: Node<'_>) -> bool {
    if hay.id() == needle.id() {
        return true;
    }
    let mut cur = hay.walk();
    hay.named_children(&mut cur)
        .any(|c| contains_node(c, needle))
}

fn allowed_method(config: &CopConfig, name: &[u8]) -> bool {
    listed(config, "AllowedMethods", name).unwrap_or_else(|| {
        matches!(name, b"lambda" | b"proc" | b"it")
    })
}

fn braces_required(config: &CopConfig, name: &[u8]) -> bool {
    listed(config, "BracesRequiredMethods", name).unwrap_or(false)
}

fn listed(config: &CopConfig, key: &str, name: &[u8]) -> Option<bool> {
    let seq = config.options.get(key)?.as_sequence()?;
    Some(seq.iter().any(|v| v.as_str().is_some_and(|s| s.as_bytes() == name)))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(BlockDelimiters, "cops/style/block_delimiters");
}
