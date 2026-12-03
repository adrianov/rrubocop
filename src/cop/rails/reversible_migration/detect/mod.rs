//! Rails/ReversibleMigration — flag irreversible schema statements in `change`.

mod context;
mod rules;

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use context::{in_change_method, in_reversible_block};
use rules::irreversible_action;

pub struct ReversibleMigration;

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if call_receiver(node).is_some()
        || !in_change_method(source, node)
        || in_reversible_block(source, node)
    {
        return None;
    }
    let method = call_method_name(source, node)?;
    let action = irreversible_action(source, node, method)?;
    Some(Hit::node(node, format!("{action} is not reversible.")))
}

impl Cop for ReversibleMigration {
    fn name(&self) -> &'static str {
        "Rails/ReversibleMigration"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/db/migrate/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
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
    crate::cop_fixture_tests!(ReversibleMigration, "cops/rails/reversible_migration");
}
