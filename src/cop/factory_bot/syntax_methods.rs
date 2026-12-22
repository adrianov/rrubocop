//! FactoryBot/SyntaxMethods — drop `FactoryBot.` inside example groups.

use tree_sitter::Node;

use super::support::{SPEC_INCLUDE, factory_bot_const, is_method};
use crate::cop::rspec::helpers::{bare_rspec_call, is_group};
use crate::cop::shared::{call_method_name, call_receiver, method_node, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SyntaxMethods;

fn report(
    cop: &SyntaxMethods,
    source: &SourceFile,
    node: Node<'_>,
    recv: Node<'_>,
    method: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let meth = method_node(node).unwrap_or(node);
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let name = std::str::from_utf8(method).unwrap_or("create");
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Use `{name}` from `FactoryBot::Syntax::Methods`."),
    );
    if push_replace(
        corrections,
        recv.start_byte(),
        meth.start_byte(),
        "",
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn inside_group(source: &SourceFile, node: Node<'_>) -> bool {
    let mut p = node.parent();
    while let Some(cur) = p {
        if matches!(cur.kind(), "do_block" | "block")
            && cur
                .parent()
                .is_some_and(|call| bare_rspec_call(source, call).is_some_and(is_group))
        {
            return true;
        }
        p = cur.parent();
    }
    false
}

impl Cop for SyntaxMethods {
    fn name(&self) -> &'static str {
        "FactoryBot/SyntaxMethods"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn default_include(&self) -> &'static [&'static str] {
        SPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        super::support::METHODS
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(method) = call_method_name(source, node) else {
            return;
        };
        if !is_method(method) {
            return;
        }
        let Some(recv) = call_receiver(node).filter(|r| factory_bot_const(source, *r)) else {
            return;
        };
        if !inside_group(source, node) {
            return;
        }
        report(self, source, node, recv, method, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SyntaxMethods, "cops/factory_bot/syntax_methods");
}
