//! Rails/PluckInWhere — use `select` instead of `pluck` within `where` queries.
//!
//! Reference: rubocop-rails 2.32.0 Rails/PluckInWhere.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct PluckInWhere;

const MSG_SELECT: &str = "Use `select` instead of `pluck` within `where` query method.";
const MSG_IDS: &str = "Use `select(:id)` instead of `ids` within `where` query method.";

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

fn method_is(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    call_method_name(source, node) == Some(name)
}

/// ActiveRecordHelper#in_where? — any `send`/`csend`/`block` ancestor calling `where`.
fn in_where(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.parent();
    while let Some(ancestor) = cur {
        match ancestor.kind() {
            "block" | "do_block" => {
                if let Some(parent) = ancestor.parent().filter(|p| is_call_kind(p.kind())) {
                    if method_is(source, parent, b"where") {
                        return true;
                    }
                }
            }
            "call" | "command" | "command_call" => {
                if method_is(source, ancestor, b"where") {
                    return true;
                }
            }
            _ => {}
        }
        cur = ancestor.parent();
    }
    false
}

/// Recursively unwrap `call` receivers down to the root one.
fn root_receiver(node: Node<'_>) -> Option<Node<'_>> {
    match call_receiver(node) {
        Some(recv) if is_call_kind(recv.kind()) => root_receiver(recv),
        other => other,
    }
}

fn offense(_source: &SourceFile, node: Node<'_>, ids: bool) -> Option<Hit> {
    let method = node.child_by_field_name("method")?;
    let (start, end) = (method.start_byte(), method.end_byte());
    let (replacement, msg) = if ids {
        ("select(:id)", MSG_IDS)
    } else {
        ("select", MSG_SELECT)
    };
    Some(Hit::new(start, end, msg.to_string()).edit(start, end, replacement))
}

fn check_call(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if !in_where(source, node) {
        return;
    }
    let conservative = config.get_str("EnforcedStyle", "conservative") != "aggressive";
    if conservative {
        let root_ok = root_receiver(node)
            .is_some_and(|r| matches!(r.kind(), "constant" | "scope_resolution"));
        if !root_ok {
            return;
        }
    }
    let ids = call_method_name(source, node) == Some(b"ids");
    emit_opt(
        cop,
        source,
        offense(source, node, ids),
        diagnostics,
        corrections,
    );
}

impl Cop for PluckInWhere {
    fn name(&self) -> &'static str {
        "Rails/PluckInWhere"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"pluck", b"ids"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_call(
            self,
            source,
            node,
            config,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(PluckInWhere, "cops/rails/pluck_in_where");

    #[test]
    fn aggressive_flags_non_const_receivers() {
        let mut config = CopConfig::default();
        config
            .options
            .insert("EnforcedStyle".into(), serde_yml::Value::String("aggressive".into()));
        crate::testutil::assert_cop_offenses_full_with_config(
            &PluckInWhere,
            b"Post.where(user_id: active_users.pluck(:id))\n                                 ^^^^^ Rails/PluckInWhere: Use `select` instead of `pluck` within `where` query method.\n",
            config,
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &PluckInWhere,
            b"Post.where(user_id: active_users.pluck(:id))\n",
            CopConfig::default(),
        );
    }
}
