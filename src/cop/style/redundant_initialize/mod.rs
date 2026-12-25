//! Style/RedundantInitialize — `initialize` that does nothing or only forwards to `super`.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_initialize.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
mod super_call;

use crate::parse::source::SourceFile;

use super_call::{all_params_required, same_args, super_body};

pub struct RedundantInitialize;

const MSG: &str = "Remove unnecessary `initialize` method.";
const MSG_EMPTY: &str = "Remove unnecessary empty `initialize` method.";

fn method_name<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    Some(node_bytes(source, node.child_by_field_name("name")?))
}


fn forwards(node: Node<'_>) -> bool {
    node.child_by_field_name("parameters")
        .map(|p| {
            let mut cur = p.walk();
            p.named_children(&mut cur).any(|c| {
                matches!(
                    c.kind(),
                    "splat_parameter" | "hash_splat_parameter" | "forward_parameter"
                )
            })
        })
        .unwrap_or(false)
}

fn comment_in_span(node: Node<'_>) -> bool {
    let mut root = node;
    while let Some(p) = root.parent() {
        root = p;
    }
    let (start, end) = (node.start_byte(), node.end_byte());
    let mut found = false;
    crate::cop::shared::for_each_descendant(root, |n| {
        if !found
            && n.kind() == "comment"
            && n.start_byte() >= start
            && n.end_byte() <= end
        {
            found = true;
        }
    });
    found
}

/// `def initialize; end` — empty body, no parameters at all.
fn empty_body(node: Node<'_>) -> Option<&'static str> {
    let empty_args = node
        .child_by_field_name("parameters")
        .map(|p| {
            let mut cur = p.walk();
            p.named_children(&mut cur).next().is_none()
        })
        .unwrap_or(true);
    empty_args.then_some(MSG_EMPTY)
}

fn body_statements<'a>(body: Node<'a>) -> Vec<Node<'a>> {
    if body.kind() == "body_statement" {
        named_stmts_excl_comments(body)
    } else {
        vec![body]
    }
}

fn body_statement<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("body")
}




fn detect<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'static str> {
    if method_name(source, node) != Some(b"initialize") {
        return None;
    }
    if forwards(node) {
        return None;
    }
    match body_statement(node) {
        None => empty_body(node),
        Some(body) => {
            // Regular defs wrap statements in `body_statement`; endless defs
            // (`def initialize = super`) carry the value directly in `body`.
            let stmts = body_statements(body);
            match stmts.as_slice() {
                // Reference `initialize_forwards?` accepts only all-required
                // parameter lists (optarg/restarg/kwarg fall out of the match).
                [only] if all_params_required(node) => super_message(source, node, *only),
                _ => None,
            }
        }
    }
}


fn super_message(source: &SourceFile, node: Node<'_>, only: Node<'_>) -> Option<&'static str> {
    match super_body(source, only)? {
        (true, _) => Some(MSG),
        (false, names) => same_args(source, node, &names).then_some(MSG),
    }
}

fn named_stmts_excl_comments(body: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = body.walk();
    body.named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .collect()
}


fn removal_span(source: &SourceFile, node: Node<'_>) -> (usize, usize) {
    let bytes = source.as_bytes();
    let line_start = bytes[..node.start_byte()]
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |p| p + 1);
    let after = node.end_byte();
    let end = if after < bytes.len() && bytes[after] == b'\n' {
        after + 1
    } else {
        after
    };
    (line_start, end)
}

impl Cop for RedundantInitialize {
    fn name(&self) -> &'static str {
        "Style/RedundantInitialize"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let allow_comments = config.get_bool("AllowComments", true);
        if allow_comments && comment_in_span(node) {
            return;
        }
        let Some(msg) = detect(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg.to_string());
        diag.highlight_length = node.end_byte() - node.start_byte();
        let (start, end) = removal_span(source, node);
        if push_replace(&mut corrections, start, end, "", self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantInitialize, "cops/style/redundant_initialize");
}
