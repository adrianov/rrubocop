//! Style/EachForSimpleLoop — range `.each` → `Integer#times`.
use tree_sitter::Node;
use crate::cop::shared::{call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;
pub struct EachForSimpleLoop;
const MSG: &str = "Use `Integer#times` for a simple loop which iterates a fixed number of times.";
impl Cop for EachForSimpleLoop {
    fn name(&self) -> &'static str { "Style/EachForSimpleLoop" }
    fn supports_autocorrect(&self) -> bool { true }
    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block"]
    }
    fn check_node(&self, source: &SourceFile, node: Node<'_>, _config: &CopConfig, diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>) {
        let Some((call, times)) = each_times(source, node) else { return; };
        let (line, col) = source.offset_to_line_col(call.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if push_replace(&mut corrections, call.start_byte(), call.end_byte(), times, self.name()) { diag.corrected = true; }
        diagnostics.push(diag);
    }
}
fn each_times<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<(Node<'a>, String)> {
    let call = block_call(block)?;
    if call_method_name(source, call) != Some(b"each") { return None; }
    if !empty_params(block) { return None; }
    let recv = unwrap(call_receiver(call)?);
    if recv.kind() != "range" { return None; }
    let (min, max) = range_ints(source, recv)?;
    Some((call, times_replacement(recv, min, max)))
}
fn block_call<'a>(block: Node<'a>) -> Option<Node<'a>> {
    let parent = block.parent()?;
    matches!(parent.kind(), "call" | "command" | "command_call").then_some(parent)
}

fn empty_params(block: Node<'_>) -> bool {
    block.child_by_field_name("parameters").is_none_or(|p| !p.named_children(&mut p.walk()).any(|c| matches!(c.kind(), "identifier" | "it")))
}
fn unwrap<'a>(n: Node<'a>) -> Node<'a> {
    if matches!(n.kind(), "begin" | "parenthesized_statements") { n.named_children(&mut n.walk()).next().unwrap_or(n) } else { n }
}
fn range_ints(source: &SourceFile, range: Node<'_>) -> Option<(i64, i64)> {
    let begin = range.child_by_field_name("begin")?;
    let end = range.child_by_field_name("end")?;
    let min = int_node(source, begin)?;
    let max = int_node(source, end)?;
    Some((min, max))
}

fn int_node(source: &SourceFile, n: Node<'_>) -> Option<i64> {
    std::str::from_utf8(node_bytes(source, n)).ok()?.parse().ok()
}

fn times_replacement(range: Node<'_>, min: i64, max: i64) -> String {
    let top = if range_exclusive(range) { max + 1 } else { max };
    format!("{}.times", top - min)
}

fn range_exclusive(range: Node<'_>) -> bool {
    let mut cur = range.walk();
    range.children(&mut cur).any(|c| !c.is_named() && c.kind() == "...")
}
#[cfg(test)]
mod tests { use super::*; crate::cop_fixture_tests!(EachForSimpleLoop, "cops/style/each_for_simple_loop"); }
