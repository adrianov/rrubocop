//! Rails/TimeZoneAssignment — `Time.zone=` instead of `Time.use_zone` block.
//!
//! Reference: rubocop-rails 2.32.0 Rails/TimeZoneAssignment.
//! The `zone` attribute persists for the rest of the Ruby runtime; using
//! `Time.use_zone` scopes the change to the block.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct TimeZoneAssignment;

const MSG: &str = "Use `Time.use_zone` with block instead of `Time.zone=`.";

/// `(const {nil? cbase} :Time)` — plain `Time` or `::Time`.
fn is_time_const(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "constant" => node_bytes(source, node) == b"Time",
        "scope_resolution" => {
            // `::Time`: the only named child is the `Time` constant.
            let mut cur = node.walk();
            let mut named = node.named_children(&mut cur);
            named.len() == 1 && node_bytes(source, named.next().unwrap()) == b"Time"
        }
        _ => false,
    }
}

fn time_zone_assignment(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"zone")
        && call_receiver(node).is_some_and(|recv| is_time_const(source, recv))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    time_zone_assignment(source, node).then(|| Hit::node(node, MSG.to_string()))
}

impl Cop for TimeZoneAssignment {
    fn name(&self) -> &'static str {
        "Rails/TimeZoneAssignment"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["spec/**/*.rb", "test/**/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        // `Time.zone = 'EST'` — the LHS is a `Time.zone` call.
        let left = node.child_by_field_name("left");
        let Some(left) = left.filter(|l| l.kind() == "call") else {
            return;
        };
        emit_opt(self, source, offense(source, left), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(TimeZoneAssignment, "cops/rails/time_zone_assignment");
}
