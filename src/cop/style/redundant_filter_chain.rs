//! Style/RedundantFilterChain — `select.any?` → `any?`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantFilterChain;

const FILTERS: &[&[u8]] = &[b"select", b"filter", b"find_all"];
const PREDICATES: &[&[u8]] = &[b"any?", b"empty?", b"none?", b"one?", b"many?", b"present?"];
const RAILS: &[&[u8]] = &[b"many?", b"present?"];

fn prefer(pred: &[u8]) -> &'static str {
    match pred {
        b"empty?" | b"none?" => "none?",
        b"present?" | b"any?" => "any?",
        b"one?" => "one?",
        b"many?" => "many?",
        _ => "any?",
    }
}

fn block_for_call(call: Node<'_>) -> bool {
    let mut cur = call.walk();
    call.children(&mut cur)
        .any(|c| matches!(c.kind(), "block" | "do_block" | "block_argument" | "block_pass"))
}

fn select_filter<'a>(source: &'a SourceFile, pred_call: Node<'a>) -> Option<(Node<'a>, &'a [u8])> {
    let recv = call_receiver(pred_call)?;
    let name = call_method_name(source, recv)?;
    if !FILTERS.contains(&name) || !block_for_call(recv) {
        return None;
    }
    Some((recv, name))
}

fn offense_msg(first: &[u8], pred: &[u8]) -> String {
    let prefer = prefer(pred);
    let first_s = std::str::from_utf8(first).unwrap_or("select");
    let second_s = std::str::from_utf8(pred).unwrap_or("any?");
    format!("Use `{prefer}` instead of `{first_s}.{second_s}`.")
}

fn skip_pred(pred: &[u8], node: Node<'_>, config: &CopConfig) -> bool {
    !PREDICATES.contains(&pred)
        || (RAILS.contains(&pred) && !config.get_bool("ActiveSupportExtensionsEnabled", false))
        || node.child_by_field_name("arguments").is_some()
        || block_for_call(node)
}

impl Cop for RedundantFilterChain {
    fn name(&self) -> &'static str {
        "Style/RedundantFilterChain"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        PREDICATES
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(pred) = call_method_name(source, node) else {
            return;
        };
        if skip_pred(pred, node, config) {
            return;
        }
        let Some((select, first)) = select_filter(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(
            method_node(select)
                .map(|m| m.start_byte())
                .unwrap_or(select.start_byte()),
        );
        diagnostics.push(self.diagnostic(source, line, col, offense_msg(first, pred)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantFilterChain, "cops/style/redundant_filter_chain");
}
