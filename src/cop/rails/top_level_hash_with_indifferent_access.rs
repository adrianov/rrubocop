//! Rails/TopLevelHashWithIndifferentAccess — soft-deprecated top-level constant.
//!
//! Reference: rubocop-rails 2.32.0 Rails/TopLevelHashWithIndifferentAccess.
//! Since Rails 5.1 prefer `ActiveSupport::HashWithIndifferentAccess`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct TopLevelHashWithIndifferentAccess;

const NAME: &[u8] = b"HashWithIndifferentAccess";
const MSG: &str = "Avoid top-level `HashWithIndifferentAccess`.";

fn rails_ok(config: &CopConfig) -> bool {
    config.get_f64("TargetRailsVersion", 5.1) >= 5.1
}

fn has_module_ancestor(mut node: Node<'_>) -> bool {
    while let Some(parent) = node.parent() {
        if parent.kind() == "module" {
            return true;
        }
        node = parent;
    }
    false
}

/// The bare name span of the constant (after any `::` cbase).
fn name_span(node: Node<'_>) -> (usize, usize) {
    match node.kind() {
        "scope_resolution" => {
            let mut cur = node.walk();
            node.named_children(&mut cur)
                .find(|c| c.kind() == "constant")
                .map(|c| (node.start_byte() + 1, c.end_byte()))
                .unwrap_or((node.start_byte(), node.end_byte()))
        }
        _ => (node.start_byte(), node.end_byte()),
    }
}

/// Is this the bare top-level name (`HWIA` or `::HWIA`)?
fn is_top_level_name(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "constant" => {
            node_bytes(source, node) == NAME
                // Namespace part of `A::HashWithIndifferentAccess` is not a
                // top-level usage.
                && !node.parent().is_some_and(|p| p.kind() == "scope_resolution")
        }
        "scope_resolution" => {
            // Only the cbase form `::HashWithIndifferentAccess` — a single
            // named child; `ActiveSupport::HashWithIndifferentAccess` has two.
            let mut cur = node.walk();
            let named: Vec<_> = node.named_children(&mut cur).collect();
            named.len() == 1 && node_bytes(source, named[0]) == NAME
        }
        _ => false,
    }
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if !is_top_level_name(source, node) {
        return None;
    }
    // `class HashWithIndifferentAccess` inside a module is a definition, not
    // a top-level reference.
    if node.parent().is_some_and(|p| p.kind() == "class") && has_module_ancestor(node) {
        return None;
    }
    let (start, end) = name_span(node);
    // RuboCop's ConstNode for `::HashWithIndifferentAccess` starts at the
    // name (the cbase token carries no range).
    Some(Hit::new(start, end, MSG.to_string()).edit(
        start,
        start,
        "ActiveSupport::".to_string(),
    ))
}

impl Cop for TopLevelHashWithIndifferentAccess {
    fn name(&self) -> &'static str {
        "Rails/TopLevelHashWithIndifferentAccess"
    }

    fn default_severity(&self) -> crate::diagnostic::Severity {
        crate::diagnostic::Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["constant", "scope_resolution"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !rails_ok(config) {
            return;
        }
        emit_opt(self, source, offense(source, node), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        TopLevelHashWithIndifferentAccess,
        "cops/rails/top_level_hash_with_indifferent_access"
    );

    #[test]
    fn disabled_below_rails_5_1() {
        let mut config = CopConfig::default();
        config.options.insert("TargetRailsVersion".into(), serde_yml::Value::from(5.0));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &TopLevelHashWithIndifferentAccess,
            b"HashWithIndifferentAccess.new\n",
            config,
        );
    }
}
