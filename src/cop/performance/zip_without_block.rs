//! Performance/ZipWithoutBlock — `zip` instead of `map { |id| [id] }`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, method_node, named_kids, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{block_of, emit_opt, sole_stmt, Hit};

pub struct ZipWithoutBlock;

fn wrap_param(source: &SourceFile, block: Node<'_>) -> Option<Vec<u8>> {
    let stmt = sole_stmt(block)?;
    if stmt.kind() != "array" {
        return None;
    }
    let elems = named_kids(stmt);
    let [elem] = elems.as_slice() else {
        return None;
    };
    if elem.kind() != "identifier" {
        return None;
    }
    let name = node_bytes(source, *elem).to_vec();
    param_matches(source, block, &name).then_some(name)
}

fn param_matches(source: &SourceFile, block: Node<'_>, name: &[u8]) -> bool {
    let Some(params) = block.child_by_field_name("parameters") else {
        return matches!(name, b"_1" | b"it");
    };
    let ids: Vec<_> = named_kids(params)
        .into_iter()
        .filter(|p| p.kind() == "identifier")
        .collect();
    matches!(ids.as_slice(), [p] if node_bytes(source, *p) == name)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if !matches!(call_method_name(source, node), Some(b"map" | b"collect")) {
        return None;
    }
    call_receiver(node)?;
    let block = block_of(node)?;
    wrap_param(source, block)?;
    let start = method_node(node)?.start_byte();
    let end = block.end_byte();
    Some(
        Hit::new(
            start,
            end,
            "Use `zip` without a block argument instead.".into(),
        )
        .edit(start, end, "zip"),
    )
}

impl Cop for ZipWithoutBlock {
    fn name(&self) -> &'static str {
        "Performance/ZipWithoutBlock"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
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
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ZipWithoutBlock, "cops/performance/zip_without_block");
}
