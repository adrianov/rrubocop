//! RSpec/HookArgument — `:each` / `:example` vs implicit hook scope.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, call_without_block_end};
use crate::cop::shared::{argument_nodes, method_node, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct HookArgument;

fn is_hook(name: &[u8]) -> bool {
    matches!(
        name,
        b"before"
            | b"after"
            | b"around"
            | b"prepend_before"
            | b"append_before"
            | b"prepend_after"
            | b"append_after"
    )
}

fn scope_sym<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let first = argument_nodes(node).into_iter().next()?;
    if !matches!(first.kind(), "simple_symbol" | "symbol") {
        return None;
    }
    let b = node_bytes(source, first);
    let name = b.strip_prefix(b":").unwrap_or(b);
    matches!(name, b"each" | b"example").then_some(name)
}

fn implicit_offense(
    source: &SourceFile,
    call: Node<'_>,
    scope: &[u8],
    cop: &HookArgument,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let meth = method_node(call).unwrap_or(call);
    let (line, col) = source.offset_to_line_col(meth.start_byte());
    let scope_name = std::str::from_utf8(scope).unwrap_or("each");
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Omit the default `{scope_name}` argument for RSpec hooks."),
    );
    if push_replace(
        corrections,
        meth.end_byte(),
        call_without_block_end(call),
        "",
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn explicit_offense(
    source: &SourceFile,
    call: Node<'_>,
    style: &str,
    cop: &HookArgument,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let meth = method_node(call).unwrap_or(call);
    let (line, col) = source.offset_to_line_col(meth.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Use `{style}` for RSpec hooks."),
    );
    let scope_arg = format!("(:{style})");
    if push_replace(
        corrections,
        meth.end_byte(),
        call_without_block_end(call),
        scope_arg,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for HookArgument {
    fn name(&self) -> &'static str {
        "RSpec/HookArgument"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(_) = bare_rspec_call(source, node).filter(|n| is_hook(n)) else {
            return;
        };
        let style = config.get_str("EnforcedStyle", "implicit");
        let scope = scope_sym(source, node);
        if style == "implicit" {
            if let Some(sym) = scope.filter(|s| matches!(s, b"each" | b"example")) {
                implicit_offense(source, node, sym, self, diagnostics, &mut corrections);
            }
            return;
        }
        let want = style.as_bytes();
        if scope == Some(want) {
            return;
        }
        explicit_offense(source, node, &style, self, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HookArgument, "cops/rspec/hook_argument");
}