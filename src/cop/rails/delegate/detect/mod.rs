//! Rails/Delegate — prefer `delegate` for trivial one-line wrappers.

mod body;
mod replace;

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use body::{private_or_protected, trivial_delegate};
use replace::delegate_line;

pub struct Delegate;

const MSG: &str = "Use `delegate` to define delegations.";

fn enforce_prefixed(config: &CopConfig) -> bool {
    config
        .options
        .get("EnforceForPrefixed")
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    let (method, to, prefix) = trivial_delegate(source, node)?;
    if prefix && !enforce_prefixed(config) {
        return None;
    }
    if private_or_protected(source, node) {
        return None;
    }
    Some(
        Hit::node(node, MSG.to_string()).edit(
            node.start_byte(),
            node.end_byte(),
            delegate_line(&method, &to, prefix),
        ),
    )
}

impl Cop for Delegate {
    fn name(&self) -> &'static str {
        "Rails/Delegate"
    }

    fn default_exclude(&self) -> &'static [&'static str] {
        &["**/controllers/**/*"]
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node, config),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Delegate, "cops/rails/delegate");
}
