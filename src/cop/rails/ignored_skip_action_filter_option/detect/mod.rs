//! Rails/IgnoredSkipActionFilterOption — `if` ignored with `only`/`except` on skip_*.

mod pairs;

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use pairs::{options_pairs, pair_key, remove_pair};

pub struct IgnoredSkipActionFilterOption;

fn skip_filter(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(
        call_method_name(source, node),
        Some(
            b"skip_after_action"
                | b"skip_around_action"
                | b"skip_before_action"
                | b"skip_action_callback"
        )
    ) && call_receiver(node).is_none()
}

fn find_key<'a>(source: &SourceFile, pairs: &[Node<'a>], k: &str) -> Option<Node<'a>> {
    pairs.iter().copied().find(|p| pair_key(source, *p) == Some(k))
}

fn has_key(source: &SourceFile, pairs: &[Node<'_>], k: &str) -> bool {
    find_key(source, pairs, k).is_some()
}

fn ignored_pair<'a>(
    source: &SourceFile,
    pairs: &[Node<'a>],
) -> Option<(Node<'a>, &'static str, &'static str)> {
    if has_key(source, pairs, "if") && has_key(source, pairs, "only") {
        Some((find_key(source, pairs, "if")?, "only", "if"))
    } else if has_key(source, pairs, "if") && has_key(source, pairs, "except") {
        Some((find_key(source, pairs, "except")?, "if", "except"))
    } else {
        None
    }
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if !skip_filter(source, node) {
        return None;
    }
    let pairs = options_pairs(node);
    let (offense, prefer, ignore) = ignored_pair(source, &pairs)?;
    let msg = format!(
        "`{ignore}` option will be ignored when `{prefer}` and `{ignore}` are used together."
    );
    let (s, e) = remove_pair(source, offense, &pairs);
    Some(Hit::node(offense, msg).edit(s, e, ""))
}

impl Cop for IgnoredSkipActionFilterOption {
    fn name(&self) -> &'static str {
        "Rails/IgnoredSkipActionFilterOption"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[
            b"skip_after_action",
            b"skip_around_action",
            b"skip_before_action",
            b"skip_action_callback",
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
    crate::cop_fixture_tests!(
        IgnoredSkipActionFilterOption,
        "cops/rails/ignored_skip_action_filter_option"
    );
}
