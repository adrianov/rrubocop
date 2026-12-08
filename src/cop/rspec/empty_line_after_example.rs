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

fn sibling_calls(block: Node<'_>) -> Option<(Vec<Node<'_>>, usize)> {
    let call = block.parent()?;
    let parent = call.parent()?;
    let mut cur = parent.walk();
    let kids: Vec<_> = parent
        .named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .collect();
    let idx = kids.iter().position(|k| k.id() == call.id())?;
    Some((kids, idx))
}

fn next_one_line_example(source: &SourceFile, block: Node<'_>) -> bool {
    let Some((kids, idx)) = sibling_calls(block) else {
        return false;
    };
    kids.get(idx + 1).is_some_and(|n| {
        call_block(*n).is_some_and(|b| example_name(source, b).is_some() && one_line(b))
    })
}

fn allow_consecutive(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    config.get_bool("AllowConsecutiveOneLiners", true)
        && one_line(node)
        && next_one_line_example(source, node)
}

fn report_blank(
    cop: &EmptyLineAfterExample,
    source: &SourceFile,
    node: Node<'_>,
    name: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let call = node.parent().unwrap_or(node);
    let insert_at = node.end_byte();
    let (line, col) = source.offset_to_line_col(call.start_byte());
    let example = std::str::from_utf8(name).unwrap_or("it");
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Add an empty line after `{example}`."),
    );
    if push_replace(corrections, insert_at, insert_at, "\n", cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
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
        // RuboCop skips the last example in a group (comments after it are fine).
        if last_sibling(node.parent().unwrap_or(node))
            || has_blank_or_end_after(source, node)
            || allow_consecutive(source, node, config)
        {
            return;
        }
        report_blank(self, source, node, name, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyLineAfterExample, "cops/rspec/empty_line_after_example");
}
