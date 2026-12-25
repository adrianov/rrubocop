//! Style/NumberedParameters — restrict numbered parameters to single-line blocks.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct NumberedParameters;

fn is_numbered_param(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "identifier" {
        return false;
    }
    let b = node_bytes(source, node);
    b.len() == 2 && b[0] == b'_' && b[1].is_ascii_digit() && b[1] != b'0'
}

/// `_N` in this block's own body; nested block/lambda bodies are separate scopes.
fn own_body_has_numbered_param(source: &SourceFile, node: Node<'_>) -> bool {
    fn walk(source: &SourceFile, node: Node<'_>, found: &mut bool) {
        if *found {
            return;
        }
        if is_numbered_param(source, node) {
            *found = true;
            return;
        }
        if matches!(node.kind(), "block" | "do_block" | "lambda") {
            return;
        }
        let mut cur = node.walk();
        for child in node.children(&mut cur) {
            walk(source, child, found);
        }
    }
    let mut found = false;
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        walk(source, child, &mut found);
    }
    found
}

/// tree-sitter equivalent of RuboCop's numblock: a block without explicit
/// parameters whose own body references `_1`…`_9`.
fn is_numblock<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let literal = match node.kind() {
        "lambda" => node.child_by_field_name("body")?,
        // A `-> ... { }` lambda is handled by its own `lambda` node; a block
        // nested directly under a lambda must not report a second offense.
        "block" | "do_block" if node.parent().is_some_and(|p| p.kind() == "lambda") => {
            return None;
        }
        "block" | "do_block" => node,
        _ => return None,
    };
    if literal.child_by_field_name("parameters").is_some() {
        return None;
    }
    own_body_has_numbered_param(source, literal).then_some(literal)
}

fn whole_span<'a>(source: &SourceFile, node: Node<'a>) -> (usize, usize) {
    if node.kind() == "lambda" {
        (node.start_byte(), node.end_byte())
    } else {
        node.parent().map_or_else(
            || (node.start_byte(), node.end_byte()),
            |p| {
                if call_method_name(source, p).is_some() {
                    (p.start_byte(), p.end_byte())
                } else {
                    (node.start_byte(), node.end_byte())
                }
            },
        )
    }
}

impl Cop for NumberedParameters {
    fn name(&self) -> &'static str {
        "Style/NumberedParameters"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block", "lambda"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        if config.get_f64("TargetRubyVersion", 2.7) < 2.7 {
            return;
        }
        let Some(literal) = is_numblock(source, node) else {
            return;
        };
        // Reference `BlockNode#multiline?`: the block delimiters' own lines,
        // not the whole `receiver { }` expression (a single-line block inside
        // a multi-line call chain stays single-line).
        let multiline = source.offset_to_line_col(literal.start_byte()).0
            != source.offset_to_line_col(literal.end_byte()).0;
        let msg = if config.get_str("EnforcedStyle", "allow_single_line") == "disallow" {
            "Avoid using numbered parameters.".to_string()
        } else if multiline {
            "Avoid using numbered parameters for multi-line blocks.".to_string()
        } else {
            return;
        };
        // Offense sits at the start of the whole expression (receiver included).
        let (start, _) = whole_span(source, node);
        let (line, col) = source.offset_to_line_col(start);
        diagnostics.push(self.diagnostic(source, line, col, msg));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NumberedParameters, "cops/style/numbered_parameters");
    fn cfg(key: &str, value: serde_yml::Value) -> CopConfig {
        let mut c = CopConfig::default();
        c.options.insert(key.into(), value);
        c
    }

    #[test]
    fn disallow_style_flags_single_line_blocks() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &NumberedParameters,
            b"collection.each { puts _1 }\n^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/NumberedParameters: Avoid using numbered parameters.\n",
            cfg("EnforcedStyle", "disallow".into()),
        );
    }

}
