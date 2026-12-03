//! Rails/LexicallyScopedActionFilter — only/except actions must be defined.

mod actions;
mod report;

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use actions::{collect_actions, defined_methods, enclosing_class};
use report::missing_msg;

pub struct LexicallyScopedActionFilter;

fn filter_call(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(method) = call_method_name(source, node) else {
        return false;
    };
    if call_receiver(node).is_some() {
        return false;
    }
    method.windows(b"action".len()).any(|w| w == b"action")
        || method.windows(b"filter".len()).any(|w| w == b"filter")
}

fn missing_actions(source: &SourceFile, node: Node<'_>) -> Option<(Vec<String>, bool)> {
    let actions = collect_actions(source, node);
    if actions.is_empty() {
        return None;
    }
    let class_node = enclosing_class(node)?;
    let defined = defined_methods(source, class_node);
    let missing: Vec<_> = actions
        .into_iter()
        .filter(|a| !defined.iter().any(|d| d == a))
        .collect();
    (!missing.is_empty()).then_some((missing, class_node.kind() == "module"))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if !filter_call(source, node) {
        return None;
    }
    let (missing, is_module) = missing_actions(source, node)?;
    Some(Hit::node(node, missing_msg(&missing, is_module)))
}

impl Cop for LexicallyScopedActionFilter {
    fn name(&self) -> &'static str {
        "Rails/LexicallyScopedActionFilter"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[
            b"before_action",
            b"after_action",
            b"around_action",
            b"before_filter",
            b"after_filter",
            b"around_filter",
            b"skip_before_action",
            b"skip_after_action",
            b"skip_around_action",
            b"prepend_before_action",
            b"prepend_after_action",
            b"prepend_around_action",
            b"append_before_action",
            b"append_after_action",
            b"append_around_action",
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
        LexicallyScopedActionFilter,
        "cops/rails/lexically_scoped_action_filter"
    );
}
