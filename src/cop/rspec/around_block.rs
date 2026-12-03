//! RSpec/AroundBlock — around must run the example.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, block_body};
use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct AroundBlock;
const MSG_NO_ARG: &str = "Test object should be passed to around block.";

fn around_block<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<(Node<'a>, Option<&'a [u8]>)> {
    let call = block.parent()?;
    if bare_rspec_call(source, call).or_else(|| call_method_name(source, call))? != b"around" {
        return None;
    }
    let params = block.child_by_field_name("parameters");
    let first = params.and_then(|p| {
        let mut cur = p.walk();
        p.named_children(&mut cur).find(|c| {
            matches!(c.kind(), "identifier" | "destructured_parameter" | "it_parameter")
        })
    });
    Some((call, first.map(|p| node_bytes(source, p))))
}

fn proxy_used(source: &SourceFile, body: Node<'_>, proxy: &[u8]) -> bool {
    let mut stack = vec![body];
    while let Some(node) = stack.pop() {
        if matches!(node.kind(), "call" | "command") {
            if let Some(recv) = call_receiver(node) {
                if recv.kind() == "identifier" && node_bytes(source, recv) == proxy
                    && call_method_name(source, node).is_some_and(|m| m == b"call" || m == b"run")
                {
                    return true;
                }
            }
        }
        if node.kind() == "yield" { return true; }
        let mut cur = node.walk();
        for child in node.children(&mut cur) { stack.push(child); }
    }
    false
}

impl Cop for AroundBlock {
    fn name(&self) -> &'static str { "RSpec/AroundBlock" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["do_block", "block"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some((call, proxy)) = around_block(source, node) else { return; };
        let Some(body) = block_body(node) else { return; };
        let Some(proxy) = proxy else {
            let (line, col) = source.offset_to_line_col(call.start_byte());
            diagnostics.push(self.diagnostic(source, line, col, MSG_NO_ARG.into()));
            return;
        };
        if proxy_used(source, body, proxy) { return; }
        let arg = String::from_utf8_lossy(proxy);
        let (line, col) = source.offset_to_line_col(call.start_byte());
        diagnostics.push(self.diagnostic(
            source, line, col,
            format!("You should call `{arg}.call` or `{arg}.run`."),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(AroundBlock, "cops/rspec/around_block");
}
