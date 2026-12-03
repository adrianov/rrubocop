//! Rails/RedundantAllowNil — `allow_nil` redundant with `allow_blank`.

mod pairs;

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use pairs::{find_pairs, pair_key, pair_val, remove_pair_range};

pub struct RedundantAllowNil;

const MSG_SAME: &str = "`allow_nil` is redundant when `allow_blank` has the same value.";
const MSG_FALSE: &str = "`allow_nil: false` is redundant when `allow_blank` is true.";

fn message(nil_val: Option<&str>, blank_val: Option<&str>) -> Option<&'static str> {
    if nil_val == blank_val {
        Some(MSG_SAME)
    } else if nil_val == Some("false") && blank_val == Some("true") {
        Some(MSG_FALSE)
    } else {
        None
    }
}

fn all_pairs(node: Node<'_>) -> Vec<Node<'_>> {
    argument_nodes(node)
        .into_iter()
        .flat_map(find_pairs)
        .collect()
}

fn find_named<'a>(source: &SourceFile, pairs: &[Node<'a>], name: &[u8]) -> Option<Node<'a>> {
    pairs
        .iter()
        .copied()
        .find(|p| pair_key(source, *p) == Some(name))
}

fn nil_blank_msg(allow_nil: Node<'_>, allow_blank: Node<'_>) -> Option<&'static str> {
    message(
        pair_val(allow_nil).map(|v| v.kind()),
        pair_val(allow_blank).map(|v| v.kind()),
    )
}

fn nil_blank_hit(source: &SourceFile, pairs: &[Node<'_>]) -> Option<Hit> {
    let allow_nil = find_named(source, pairs, b"allow_nil")?;
    let allow_blank = find_named(source, pairs, b"allow_blank")?;
    let msg = nil_blank_msg(allow_nil, allow_blank)?;
    let (start, end) = remove_pair_range(source, allow_nil, pairs);
    Some(Hit::node(allow_nil, msg.to_string()).edit(start, end, ""))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if call_method_name(source, node) != Some(b"validates") {
        return None;
    }
    nil_blank_hit(source, &all_pairs(node))
}

impl Cop for RedundantAllowNil {
    fn name(&self) -> &'static str {
        "Rails/RedundantAllowNil"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"validates"]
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
    crate::cop_fixture_tests!(RedundantAllowNil, "cops/rails/redundant_allow_nil");
}
