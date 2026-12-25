//! Style/DoubleNegation — avoid `!!` outside allowed return contexts.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/double_negation.rb

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod last_child;
use last_child::{def_last_child, is_parser_begin, source_line_of_end};

pub struct DoubleNegation;

const MSG: &str = "Avoid the use of double negation (`!!`).";

fn is_bang(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "unary"
        && node_bytes(source, node).starts_with(b"!")
        && node
            .children(&mut node.walk())
            .any(|c| !c.is_named() && node_bytes(source, c) == b"!")
}

/// `!!x` : outer unary whose operand is another unary bang.
fn double_negative<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let inner = node.named_child(0)?;
    (is_bang(source, node) && is_bang(source, inner)).then_some(node)
}

fn def_like(kind: &str) -> bool {
    matches!(kind, "method" | "singleton_method")
}

fn define_method_block(source: &SourceFile, node: Node<'_>) -> bool {
    if !matches!(node.kind(), "block" | "do_block") {
        return false;
    }
    // The `define_method` call is the block's parent (field `block`).
    node.parent()
        .and_then(|call| call_method_name(source, call))
        .is_some_and(|m| m == b"define_method" || m == b"define_singleton_method")
}

fn find_def_node<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let parent = node.parent()?;
    if def_like(parent.kind()) || define_method_block(source, parent) {
        return Some(parent);
    }
    find_def_node(source, parent)
}

fn find_conditional<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let parent = node.parent()?;
    if matches!(parent.kind(), "if" | "elsif" | "while" | "until" | "case" | "case_match") {
        return Some(parent);
    }
    find_conditional(source, parent)
}

fn find_parent_not_enumerable<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let parent = node.parent()?;
    if matches!(parent.kind(), "pair" | "hash" | "array") {
        return find_parent_not_enumerable(source, parent);
    }
    Some(parent)
}

fn end_of_method_definition(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(def_node) = find_def_node(source, node) else {
        return false;
    };
    let Some(body) = def_node.child_by_field_name("body") else {
        return false;
    };
    let Some(last_child) = def_last_child(body) else {
        return false;
    };
    match find_conditional(source, node) {
        Some(cond) => conditional_tail(source, node, last_child, cond),
        None if matches!(last_child.kind(), "pair" | "hash")
            || last_child.parent().is_some_and(|p| p.kind() == "array") => false,
        None => source_line_of_end(last_child) <= source_line_of_end(node),
    }
}

/// Comparison when the node is inside a conditional body.
fn conditional_tail(
    source: &SourceFile,
    node: Node<'_>,
    last_child: Node<'_>,
    cond: Node<'_>,
) -> bool {
    let parent = find_parent_not_enumerable(source, node);
    if parent.is_some_and(|p| is_parser_begin(p)) {
        source_line_of_end(node) == source_line_of_end(parent.unwrap())
    } else {
        source_line_of_end(last_child) <= source_line_of_end(cond)
    }
}

fn allowed_in_returns(source: &SourceFile, node: Node<'_>) -> bool {
    node.parent().is_some_and(|p| p.kind() == "return")
        || end_of_method_definition(source, node)
}

impl Cop for DoubleNegation {
    fn name(&self) -> &'static str {
        "Style/DoubleNegation"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["unary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if double_negative(source, node).is_none() {
            return;
        }
        if config.get_str("EnforcedStyle", "allowed_in_returns") == "allowed_in_returns"
            && allowed_in_returns(source, node)
        {
            return;
        }
        report(self, source, node, diagnostics, corrections.as_deref_mut());
    }
}

fn report(
    cop: &DoubleNegation,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let bang = node
        .children(&mut node.walk())
        .find(|c| !c.is_named() && node_bytes(source, *c) == b"!")
        .unwrap_or(node);
    let (line, col) = source.offset_to_line_col(bang.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = 1;
    if let Some(corr) = corrections {
        push_bang_corrections(corr, cop, bang, node);
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// `!!x` → `!x.nil?`: delete the outer `!` and append `.nil?`.
fn push_bang_corrections(
    corr: &mut Vec<Correction>,
    cop: &DoubleNegation,
    bang: Node<'_>,
    node: Node<'_>,
) {
    corr.push(Correction {
        start: bang.start_byte(),
        end: bang.end_byte(),
        replacement: String::new(),
        cop_name: cop.name(),
        cop_index: 0,
    });
    corr.push(Correction {
        start: node.end_byte(),
        end: node.end_byte(),
        replacement: ".nil?".into(),
        cop_name: cop.name(),
        cop_index: 0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DoubleNegation, "cops/style/double_negation");

    fn config(style: &str) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("EnforcedStyle".into(), serde_yml::Value::from(style));
        cfg
    }


    #[test]
    fn forbidden_style_flags_return_context() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &DoubleNegation,
            b"def foo?\n  !!return_value\n  ^^^^^^^^^^^^^^^ Style/DoubleNegation: Avoid the use of double negation (`!!`).\nend\n",
            config("forbidden"),
        );
    }
}
