//! Style/MixinUsage — `include`/`extend`/`prepend` must live in a class/module.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MixinUsage;

const MSG: &str = "`{statement}` is used at the top level. Use inside `class` or `module`.";

const MIXIN_METHODS: &[&[u8]] = &[b"include", b"extend", b"prepend"];

fn is_mixin_send(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    // Bare `include M` — no receiver, exactly one constant argument.
    if node.child_by_field_name("receiver").is_some() {
        return None;
    }
    let method = call_method_name(source, node)?;
    if !MIXIN_METHODS.contains(&method) {
        return None;
    }
    let args = argument_nodes(node);
    match args.as_slice() {
        [arg] if matches!(arg.kind(), "constant" | "scope_resolution") => Some(match method {
            b"include" => "include",
            b"extend" => "extend",
            _ => "prepend",
        }),
        _ => None,
    }
}

/// RuboCop `in_top_level_scope?`: root, or wrapped only by `begin`/`if`/`def`
/// constructs that are themselves top-level.
fn in_top_level_scope(node: Node<'_>) -> bool {
    let mut cur = node.parent();
    while let Some(parent) = cur {
        match parent.kind() {
            "program" => return true,
            "begin_block" | "if" | "method" => cur = parent.parent(),
            // Branch/body wrappers are transparent.
            "then" | "else" | "body_statement" | "parenthesized_statements" => cur = parent.parent(),
            _ => return false,
        }
    }
    false
}

impl Cop for MixinUsage {
    fn name(&self) -> &'static str {
        "Style/MixinUsage"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"include", b"extend", b"prepend"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(statement) = is_mixin_send(source, node) else {
            return;
        };
        if !in_top_level_scope(node) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let msg = MSG.replace("{statement}", statement);
        let mut diag = self.diagnostic(source, line, col, msg);
        diag.highlight_length =
            node.end_byte() - node.start_byte();
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MixinUsage, "cops/style/mixin_usage");
}
