//! Rails/TransactionExitStatement — `raise`/`next` instead of exits in
//! transactions.
//!
//! Reference: rubocop-rails 2.32.0 Rails/TransactionExitStatement.
//! Disabled on Rails >= 7.2 (historical transaction behavior restored).

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct TransactionExitStatement;

const MSG: &str =
    "Exit statement `%<statement>s` is not allowed. Use `raise` (rollback) or `next` (commit).";
const BUILT_IN_TRANSACTION_METHODS: &[&[u8]] = &[b"transaction", b"with_lock"];

fn is_transaction_method(config: &CopConfig, name: &[u8]) -> bool {
    if BUILT_IN_TRANSACTION_METHODS.contains(&name) {
        return true;
    }
    match config.options.get("TransactionMethods") {
        Some(serde_yml::Value::Sequence(items)) => items.iter().any(|item| {
            item.as_str().is_some_and(|s| s.as_bytes() == name)
        }),
        _ => false,
    }
}

/// Exit-statement label: `return`, `break`, or the call's method name.
fn statement_label(source: &SourceFile, node: Node<'_>) -> String {
    match node.kind() {
        "return" => "return".to_string(),
        "break" => "break".to_string(),
        _ => String::from_utf8_lossy(call_method_name(source, node).unwrap_or(b"throw"))
            .into_owned(),
    }
}

/// Keyword statements must be named nodes — unnamed children are the bare
/// keyword tokens with the same kind string.
fn is_exit_statement(source: &SourceFile, node: Node<'_>) -> bool {
    (matches!(node.kind(), "return" | "break") && node.is_named())
        || (is_call_kind(node.kind())
            && call_receiver(node).is_none()
            && call_method_name(source, node) == Some(b"throw"))
}

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

fn is_block_kind(kind: &str) -> bool {
    matches!(kind, "block" | "do_block")
}

/// Nearest enclosing block's transaction-call method name.
fn nearest_block_method_name(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    let mut cur = node;
    while let Some(parent) = cur.parent() {
        if is_block_kind(parent.kind()) {
            let call = parent.parent()?;
            return call_method_name(source, call).map(|n| n.to_vec());
        }
        cur = parent;
    }
    None
}

/// The do-block attached to the transaction call, unwrapped to its body.
fn transaction_body<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    let block = node.children(&mut cur).find(|c| is_block_kind(c.kind()))?;
    let mut cur = block.walk();
    block
        .children(&mut cur)
        .find(|c| c.kind() == "body_statement" || c.kind() == "block_body")
}

fn offense(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<Vec<Hit>> {
    if config.get_f64("TargetRailsVersion", 5.0) >= 7.2 {
        return None;
    }
    let name = call_method_name(source, node)?;
    if !is_transaction_method(config, name) {
        return None;
    }
    let body = transaction_body(node)?;
    let mut hits = Vec::new();
    collect_exits(source, body, config, &mut hits);
    (!hits.is_empty()).then_some(hits)
}

fn collect_exits(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    hits: &mut Vec<Hit>,
) {
    if is_exit_statement(source, node) {
        let skipped = node.kind() == "break"
            && nearest_block_method_name(source, node)
                .is_some_and(|m| !is_transaction_method(config, &m));
        if !skipped {
            let label = statement_label(source, node);
            hits.push(Hit::node(node, MSG.replace("%<statement>s", &label)));
        }
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        collect_exits(source, child, config, hits);
    }
}

impl Cop for TransactionExitStatement {
    fn name(&self) -> &'static str {
        "Rails/TransactionExitStatement"
    }

    fn supports_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        // Name filtering is config-dependent (TransactionMethods), so the
        // walker dispatches every call and `offense` filters by method name.
        &["call", "command", "command_call"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if let Some(hits) = offense(source, node, config) {
            for hit in hits {
                emit_opt(self, source, Some(hit), diagnostics, &mut corrections);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(TransactionExitStatement, "cops/rails/transaction_exit_statement");

    fn with_transaction_methods() -> CopConfig {
        let mut config = CopConfig::default();
        config.options.insert(
            "TransactionMethods".into(),
            serde_yml::Value::Sequence(vec![serde_yml::Value::String("custom_transaction".into())]),
        );
        config
    }

    #[test]
    fn custom_transaction_methods_are_checked() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &TransactionExitStatement,
            b"CustomModel.custom_transaction do\n  return if user.active?\n  ^^^^^^ Rails/TransactionExitStatement: Exit statement `return` is not allowed. Use `raise` (rollback) or `next` (commit).\nend\n",
            with_transaction_methods(),
        );
    }

    #[test]
    fn custom_methods_clean_by_default() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &TransactionExitStatement,
            b"CustomModel.custom_transaction do\n  return if user.active?\nend\n",
            CopConfig::default(),
        );
    }

    #[test]
    fn nested_break_in_plain_block_is_skipped() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &TransactionExitStatement,
            b"Record.transaction do\n  items.each do |item|\n    break if item.bad?\n  end\nend\n",
            CopConfig::default(),
        );
    }
}
