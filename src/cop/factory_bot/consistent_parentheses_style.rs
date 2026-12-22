//! FactoryBot/ConsistentParenthesesStyle — require or omit factory-call parentheses.

use tree_sitter::Node;

use super::support::{SPEC_INCLUDE, factory_call, parenthesized};
use crate::cop::shared::{
    argument_nodes, call_method_name, method_node, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ConsistentParenthesesStyle;

const REQUIRE: &str = "Prefer method call with parentheses";
const OMIT: &str = "Prefer method call without parentheses";

fn first_ok(node: Node<'_>) -> bool {
    argument_nodes(node).first().is_some_and(|a| {
        matches!(
            a.kind(),
            "simple_symbol" | "symbol" | "string" | "call" | "command" | "identifier"
        )
    })
}

fn ambiguous(node: Node<'_>) -> bool {
    node.parent().is_some_and(|p| {
        matches!(
            p.kind(),
            "call" | "command" | "command_call" | "pair" | "array" | "binary" | "if" | "conditional"
        ) || setter_assign(p)
    })
}

fn setter_assign(node: Node<'_>) -> bool {
    node.kind() == "assignment"
        && node.child_by_field_name("left").is_some_and(|left| {
            matches!(left.kind(), "call" | "element_reference" | "scope_resolution")
        })
}

fn same_line(source: &SourceFile, call: Node<'_>, arg: Node<'_>) -> bool {
    source.offset_to_line_col(call.start_byte()).0 == source.offset_to_line_col(arg.start_byte()).0
}

fn omit_hash(node: Node<'_>) -> bool {
    argument_nodes(node).iter().any(|a| {
        a.kind() == "hash"
            && {
                let mut cur = a.walk();
                a.named_children(&mut cur).any(|c| {
                    c.kind() == "pair"
                        && c.child_by_field_name("value")
                            .is_some_and(|v| v.kind() == "hash_key_symbol")
                })
            }
    })
}

fn add_parens(
    call: Node<'_>,
    corrections: &mut Option<&mut Vec<Correction>>,
    cop: &'static str,
) -> bool {
    let args = argument_nodes(call);
    let Some(first) = args.first() else {
        return false;
    };
    let meth = method_node(call).unwrap_or(call);
    let a = push_replace(
        corrections,
        meth.end_byte(),
        first.start_byte(),
        "(",
        cop,
    );
    let b = push_replace(corrections, call.end_byte(), call.end_byte(), ")", cop);
    a && b
}

fn remove_parens(
    call: Node<'_>,
    corrections: &mut Option<&mut Vec<Correction>>,
    cop: &'static str,
) -> bool {
    let Some(list) = call.child_by_field_name("arguments") else {
        return false;
    };
    let open = list.start_byte();
    let close = list.end_byte().saturating_sub(1);
    let a = push_replace(corrections, open, open + 1, " ", cop);
    let b = push_replace(corrections, close, close + 1, "", cop);
    a && b
}

impl Cop for ConsistentParenthesesStyle {
    fn name(&self) -> &'static str {
        "FactoryBot/ConsistentParenthesesStyle"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        SPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        super::support::METHODS
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if skip_call(source, node, config) {
            return;
        }
        let style = config.get_str("EnforcedStyle", "require_parentheses");
        if style == "omit_parentheses" {
            report_omit(self, source, node, diagnostics, &mut corrections);
        } else {
            report_require(self, source, node, diagnostics, &mut corrections);
        }
    }
}

fn skip_call(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    if !factory_call(source, node) || !first_ok(node) || ambiguous(node) {
        return true;
    }
    if call_method_name(source, node) == Some(b"generate") && argument_nodes(node).len() != 1 {
        return true;
    }
    config.get_bool("ExplicitOnly", false) && crate::cop::shared::call_receiver(node).is_none()
}

fn report_omit(
    cop: &ConsistentParenthesesStyle,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if !parenthesized(node) {
        return;
    }
    let Some(first) = argument_nodes(node).first().copied() else {
        return;
    };
    if !same_line(source, node, first) || omit_hash(node) {
        return;
    }
    push_style(cop, source, node, OMIT, diagnostics, corrections, false);
}

fn report_require(
    cop: &ConsistentParenthesesStyle,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if parenthesized(node) {
        return;
    }
    push_style(cop, source, node, REQUIRE, diagnostics, corrections, true);
}

fn push_style(
    cop: &ConsistentParenthesesStyle,
    source: &SourceFile,
    node: Node<'_>,
    msg: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
    add: bool,
) {
    let meth = method_node(node).unwrap_or(node);
    let (line, col) = source.offset_to_line_col(meth.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg.into());
    let ok = if add {
        add_parens(node, corrections, cop.name())
    } else {
        remove_parens(node, corrections, cop.name())
    };
    if ok {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        ConsistentParenthesesStyle,
        "cops/factory_bot/consistent_parentheses_style"
    );
}
