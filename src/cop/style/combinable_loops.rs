//! Style/CombinableLoops — consecutive loops over the same data that can be
//! combined into a single loop.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct CombinableLoops;

impl Cop for CombinableLoops {
    fn name(&self) -> &'static str {
        "Style/CombinableLoops"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "for"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if let Some(parent) = node.parent() {
            if loop_pair(source, node, parent) {
                let (line, col) = source.offset_to_line_col(node.start_byte());
                diagnostics.push(self.diagnostic(
                    source,
                    line,
                    col,
                    "Combine this loop with the previous loop.".to_string(),
                ));
            }
        }
    }
}

/// True when `node` and its left sibling are a combinable loop pair.
fn loop_pair(source: &SourceFile, node: Node<'_>, parent: Node<'_>) -> bool {
    if !matches!(
        parent.kind(),
        "body_statement" | "begin" | "else" | "ensure" | "program" | "do"
    ) {
        return false;
    }
    match node.kind() {
        "call" => {
            is_looping_method(source, node)
                && same_block_loop(source, node, left_sibling(node, parent))
                && body_present(node)
        }
        "for" => same_for_loop(source, node, left_sibling(node, parent)),
        _ => false,
    }
}

fn is_looping_method(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(name) = call_method_name(source, node) else {
        return false;
    };
    let name = String::from_utf8_lossy(name).into_owned();
    name.starts_with("each") || name.ends_with("_each")
}

fn left_sibling<'a>(node: Node<'a>, parent: Node<'a>) -> Option<Node<'a>> {
    let mut cur = parent.walk();
    let mut prev: Option<Node<'_>> = None;
    for child in parent.children(&mut cur).filter(|c| c.is_named()) {
        if child.id() == node.id() {
            return prev;
        }
        prev = Some(child);
    }
    None
}

/// Sibling is a `for` loop over the same collection.
fn same_for_loop(source: &SourceFile, node: Node<'_>, sibling: Option<Node<'_>>) -> bool {
    let Some(s) = sibling else {
        return false;
    };
    let (Some(c1), Some(c2)) = (for_collection(source, node), for_collection(source, s)) else {
        return false;
    };
    s.kind() == "for" && c1 == c2
}

/// Sibling is a block/do_block loop with the same method, receiver, and args.
fn same_block_loop(
    source: &SourceFile,
    node: Node<'_>,
    sibling: Option<Node<'_>>,
) -> bool {
    let Some(sibling) = sibling else {
        return false;
    };
    if !matches!(sibling.kind(), "call") {
        return false;
    }
    if !is_looping_method(source, sibling) {
        return false;
    }
    if call_method_name(source, sibling) != call_method_name(source, node) {
        return false;
    }
    if call_receiver_text(source, sibling) != call_receiver_text(source, node) {
        return false;
    }
    if args_text(source, sibling) != args_text(source, node) {
        return false;
    }
    body_present(sibling)
}

fn body_present(node: Node<'_>) -> bool {
    let block = node.child_by_field_name("block");
    let Some(block) = block else {
        return false;
    };
    matches!(block.kind(), "block" | "do_block") && block_has_body(block)
}

fn block_has_body(block: Node<'_>) -> bool {
    match block.child_by_field_name("body") {
        Some(body) => body.end_byte() > body.start_byte(),
        None => false,
    }
}

fn call_receiver_text(source: &SourceFile, node: Node<'_>) -> Option<String> {
    call_receiver(node).map(|r| text(source, r))
}

fn args_text(source: &SourceFile, node: Node<'_>) -> String {
    node.child_by_field_name("arguments")
        .map(|a| text(source, a))
        .unwrap_or_default()
}

/// Text of the `for x in <collection>` collection.
fn for_collection(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let value = node.child_by_field_name("value")?;
    Some(text(source, value))
}

fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(CombinableLoops, "cops/style/combinable_loops");
}
