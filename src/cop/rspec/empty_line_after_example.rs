//! RSpec/EmptyLineAfterExample — blank line after example blocks.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, call_block, has_blank_or_end_after, is_example, last_sibling,
};
use crate::cop::shared::{call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyLineAfterExample;

fn example_name<'a>(source: &'a SourceFile, block: Node<'_>) -> Option<&'a [u8]> {
    let call = block.parent()?;
    if call_block(call) != Some(block) {
        return None;
    }
    bare_rspec_call(source, call)
        .or_else(|| call_method_name(source, call))
        .filter(|m| is_example(m))
}

fn one_line(block: Node<'_>) -> bool {
    block.start_position().row == block.end_position().row
}

fn next_one_line_example(source: &SourceFile, block: Node<'_>) -> bool {
    let Some(parent) = block.parent().and_then(|c| c.parent()) else {
        return false;
    };
    let mut cur = parent.walk();
    let kids: Vec<_> = parent
        .named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .collect();
    let Some(idx) = kids.iter().position(|k| k.id() == block.parent().unwrap().id()) else {
        return false;
    };
    kids.get(idx + 1).is_some_and(|n| {
        call_block(*n).is_some_and(|b| example_name(source, b).is_some() && one_line(b))
    })
}

impl Cop for EmptyLineAfterExample {
    fn name(&self) -> &'static str {
        "RSpec/EmptyLineAfterExample"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["do_block", "block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(name) = example_name(source, node) else {
            return;
        };
        if !last_sibling(node.parent().unwrap_or(node)) {
            // still need separating line unless consecutive one-liners allowed
        }
        if has_blank_or_end_after(source, node) {
            return;
        }
        let allow = config.get_bool("AllowConsecutiveOneLiners", true);
        if allow && one_line(node) && next_one_line_example(source, node) {
            return;
        }
        let call = node.parent().unwrap_or(node);
        let insert_at = node.end_byte();
        let (line, col) = source.offset_to_line_col(call.start_byte());
        let example = std::str::from_utf8(name).unwrap_or("it");
        let mut diag = self.diagnostic(
            source,
            line,
            col,
            format!("Add an empty line after `{example}`."),
        );
        if push_replace(&mut corrections, insert_at, insert_at, "\n", self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
        let _ = last_sibling;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyLineAfterExample, "cops/rspec/empty_line_after_example");
}
