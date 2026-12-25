//! Style/CollectionCompact — use `compact` / `compact!` instead of custom
//! nil-rejection logic.

pub(crate) mod selector;

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_text};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct CollectionCompact;

const METHODS: &[&[u8]] = &[
    b"reject",
    b"reject!",
    b"select",
    b"select!",
    b"filter",
    b"filter!",
    b"grep_v",
];

impl Cop for CollectionCompact {
    fn name(&self) -> &'static str {
        "Style/CollectionCompact"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        METHODS
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(name) = call_method_name(source, node) else {
            return;
        };
        if !METHODS.contains(&name) || allowed_receiver(source, node, config) {
            return;
        }
        let Some((start_byte, end_byte)) = selector::offense_range(source, node, name) else {
            return;
        };
        report(self, source, start_byte, end_byte, name, diagnostics);
    }
}

fn report(
    cop: &CollectionCompact,
    source: &SourceFile,
    start_byte: usize,
    end_byte: usize,
    name: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let good = if name.ends_with(b"!") {
        "compact!"
    } else {
        "compact"
    };
    let bad = String::from_utf8_lossy(&source.as_bytes()[start_byte..end_byte]);
    let (line, col) = source.offset_to_line_col(start_byte);
    diagnostics.push(cop.diagnostic(
        source,
        line,
        col,
        format!("Use `{good}` instead of `{bad}`."),
    ));
}

fn allowed_receiver(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    let Some(recv) = call_receiver(node) else {
        return false;
    };
    allowed_receivers(config)
        .iter()
        .any(|a| *a == node_text(source, recv))
}

fn allowed_receivers(config: &CopConfig) -> Vec<&str> {
    let default = &["params"];
    config
        .options
        .get("AllowedReceivers")
        .and_then(|v| v.as_sequence())
        .map(|seq| seq.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>())
        .unwrap_or_else(|| default.to_vec().iter().copied().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(CollectionCompact, "cops/style/collection_compact");
}
