//! Performance/MapMethodChain — collapse `map(&:a).map(&:b)` into one block.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, named_kids, node_bytes, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MapMethodChain;

fn map_sym<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    if !matches!(call_method_name(source, node), Some(b"map" | b"collect")) {
        return None;
    }
    let args = argument_nodes(node);
    let [arg] = args.as_slice() else {
        return None;
    };
    if arg.kind() != "block_argument" {
        return None;
    }
    let inner = named_kids(*arg).into_iter().next()?;
    symbol_name(source, inner)
}

fn symbol_name<'a>(source: &'a SourceFile, inner: Node<'_>) -> Option<&'a str> {
    (inner.kind() == "simple_symbol").then_some(())?;
    let bytes = node_bytes(source, inner);
    std::str::from_utf8(bytes.strip_prefix(b":").unwrap_or(bytes)).ok()
}

fn chain<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Vec<String>)> {
    let mut args = vec![map_sym(source, node)?.to_string()];
    let mut cur = node;
    let mut begin = None;
    while let Some(recv) = call_receiver(cur) {
        let Some(sym) = map_sym(source, recv) else {
            break;
        };
        args.insert(0, sym.to_string());
        begin = Some(recv);
        cur = recv;
    }
    let begin = begin?;
    (args.len() >= 2).then_some((begin, args))
}

fn inner_map(source: &SourceFile, node: Node<'_>) -> bool {
    node.parent().is_some_and(|parent| {
        map_sym(source, parent).is_some()
            && call_receiver(parent).is_some_and(|r| r.id() == node.id())
    })
}

fn report_chain(
    cop: &MapMethodChain,
    source: &SourceFile,
    node: Node<'_>,
    begin: Node<'_>,
    args: &[String],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let method = String::from_utf8_lossy(call_method_name(source, begin).unwrap_or(b"map"));
    let msg = format!(
        "Use `{method} {{ |x| x.{} }}` instead of `{method}` method chain.",
        args.join(".")
    );
    push_chain(cop, source, node, chain_start(begin), msg, diagnostics);
}

fn chain_start(begin: Node<'_>) -> usize {
    method_node(begin)
        .map(|m| m.start_byte())
        .unwrap_or(begin.start_byte())
}

fn push_chain(
    cop: &MapMethodChain,
    source: &SourceFile,
    node: Node<'_>,
    start: usize,
    msg: String,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = node_text(source, node).chars().count().max(1);
    diagnostics.push(diag);
}

impl Cop for MapMethodChain {
    fn name(&self) -> &'static str {
        "Performance/MapMethodChain"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"map", b"collect"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        if inner_map(source, node) {
            return;
        }
        let Some((begin, args)) = chain(source, node) else {
            return;
        };
        report_chain(self, source, node, begin, &args, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MapMethodChain, "cops/performance/map_method_chain");
}
