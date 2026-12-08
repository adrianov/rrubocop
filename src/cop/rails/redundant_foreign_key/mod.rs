//! Rails/RedundantForeignKey — default `foreign_key:` is redundant.

mod pairs;

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use pairs::{assoc_name, default_fk, pair_key, pair_val_text, pairs_of};

pub struct RedundantForeignKey;

const MSG: &str = "Specifying the default value for `foreign_key` is redundant.";

fn remove_range(source: &SourceFile, fk_pair: Node<'_>) -> (usize, usize) {
    let mut start = fk_pair.start_byte();
    let bytes = source.as_bytes();
    while start > 0 && (bytes[start - 1] == b' ' || bytes[start - 1] == b',') {
        start -= 1;
    }
    (start, fk_pair.end_byte())
}

fn association_method<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let method = call_method_name(source, node)?;
    if !matches!(
        method,
        b"belongs_to" | b"has_one" | b"has_many" | b"has_and_belongs_to_many"
    ) || call_receiver(node).is_some()
    {
        return None;
    }
    Some(method)
}

fn fk_pair_of<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    pairs_of(node)
        .into_iter()
        .find(|p| pair_key(source, *p).as_deref() == Some("foreign_key"))
}

fn default_fk_pair<'a>(
    source: &SourceFile,
    node: Node<'a>,
    method: &[u8],
) -> Option<(Node<'a>, (usize, usize))> {
    let assoc = assoc_name(source, node)?;
    let pairs = pairs_of(node);
    let fk_pair = fk_pair_of(source, node)?;
    let fk = pair_val_text(source, fk_pair)?;
    let default = default_fk(source, node, method, &assoc, &pairs)?;
    (fk == default).then(|| (fk_pair, remove_range(source, fk_pair)))
}

fn has_scope_lambda(node: Node<'_>) -> bool {
    crate::cop::shared::argument_nodes(node)
        .iter()
        .any(|a| matches!(a.kind(), "lambda" | "block" | "do_block"))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    // RuboCop's node pattern only matches `assoc :name, foreign_key: ...` (hash as
    // second arg). A scope lambda between name and options is not flagged.
    if has_scope_lambda(node) {
        return None;
    }
    let method = association_method(source, node)?;
    let (fk_pair, (start, end)) = default_fk_pair(source, node, method)?;
    Some(Hit::node(fk_pair, MSG.to_string()).edit(start, end, ""))
}

impl Cop for RedundantForeignKey {
    fn name(&self) -> &'static str {
        "Rails/RedundantForeignKey"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[
            b"belongs_to",
            b"has_one",
            b"has_many",
            b"has_and_belongs_to_many",
        ]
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
    crate::cop_fixture_tests!(RedundantForeignKey, "cops/rails/redundant_foreign_key");
}
