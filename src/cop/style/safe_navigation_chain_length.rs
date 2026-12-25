//! Style/SafeNavigationChainLength — flag `&.` chains longer than `Max` calls.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/safe_navigation_chain_length.rb

use tree_sitter::Node;

use crate::cop::shared::call_receiver;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SafeNavigationChainLength;

fn msg(max: usize) -> String {
    format!("Avoid safe navigation chains longer than {max} calls.")
}

fn is_safe_nav(node: Node<'_>) -> bool {
    call_receiver(node).is_some() && {
        let mut cur = node.walk();
        node.children(&mut cur).any(|c| !c.is_named() && c.kind() == "&.")
    }
}

/// The reference walks parser-AST parents: consecutive csend ancestors, and
/// a call carrying a block is an intermediate `block` node there, so the
/// chain neither climbs past it nor counts it.
fn safe_nav_chains(node: Node<'_>) -> Vec<Node<'_>> {
    let mut chains = Vec::new();
    let mut cur = node;
    while cur.child_by_field_name("block").is_none() {
        let Some(p) = cur.parent() else { break };
        if !is_safe_nav(p) {
            break;
        }
        chains.push(p);
        cur = p;
    }
    chains
}

impl Cop for SafeNavigationChainLength {
    fn name(&self) -> &'static str {
        "Style/SafeNavigationChainLength"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if !is_safe_nav(node) {
            return;
        }
        let max = config.get_usize("Max", 2);
        let chains = safe_nav_chains(node);
        // Reference counts ancestor csends only: quiet when chains.size < max.
        if chains.len() < max {
            return;
        }
        let _ = corrections; // no autocorrect in the reference
        // Reference offense location is `chains.last` — the outermost call of
        // the run. Every qualifying csend of a chain shares that location, and
        // the reference reports it once.
        let top = chains.last().copied().unwrap_or(node);
        let (line, col) = source.offset_to_line_col(top.start_byte());
        if diagnostics
            .iter()
            .any(|d| d.location.line == line && d.location.column == col)
        {
            return;
        }
        self.report(source, diagnostics, top, max);
    }
}

impl SafeNavigationChainLength {
    /// Offense on the outermost chain call, like `safe_navigation_chains.last`.
    fn report(
        &self,
        source: &SourceFile,
        diagnostics: &mut Vec<Diagnostic>,
        top: Node<'_>,
        max: usize,
    ) {
        let (line, col) = source.offset_to_line_col(top.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg(max));
        diag.highlight_length = top.end_byte() - top.start_byte();
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offense_fixture() {
        crate::testutil::assert_cop_offenses_full(
            &SafeNavigationChainLength,
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/cops/style/safe_navigation_chain_length/offense.rb"
            )),
        );
    }

    #[test]
    fn no_offense_fixture() {
        crate::testutil::assert_cop_no_offenses_full(
            &SafeNavigationChainLength,
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/cops/style/safe_navigation_chain_length/no_offense.rb"
            )),
        );
    }

    #[test]
    fn respects_custom_max() {
        let mut config = CopConfig::default();
        config.options.insert("Max".into(), serde_yml::Value::from(1));
        crate::testutil::assert_cop_offenses_full_with_config(
            &SafeNavigationChainLength,
            b"user&.account&.name\n^^^^^^^^^^^^^^^^^^^^ Style/SafeNavigationChainLength: Avoid safe navigation chains longer than 1 calls.\n",
            config,
        );
    }
}
