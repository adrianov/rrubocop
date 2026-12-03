//! Style/TrivialAccessors — prefer `attr_reader` / `attr_writer`.

mod detect;

use tree_sitter::Node;

use crate::cop::shared::{node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;
use detect::{accessor_kind, in_class_like};

pub struct TrivialAccessors;

impl Cop for TrivialAccessors {
    fn name(&self) -> &'static str {
        "Style/TrivialAccessors"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method", "singleton_method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !in_class_like(node) {
            return;
        }
        if node.kind() == "singleton_method" && config.get_bool("IgnoreClassMethods", false) {
            return;
        }
        let Some(kind) = accessor_kind(source, node, config) else {
            return;
        };
        emit(self, source, node, kind, diagnostics, &mut corrections);
    }
}

fn emit(
    cop: &TrivialAccessors,
    source: &SourceFile,
    node: Node<'_>,
    kind: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(name_node) = node.child_by_field_name("name") else {
        return;
    };
    let name = node_text(source, name_node);
    let (line, col) = source.offset_to_line_col(name_node.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Use `attr_{kind}` to define trivial {kind} methods."),
    );
    if let Some(rep) = attr_replacement(kind, &name) {
        if push_replace(
            corrections,
            node.start_byte(),
            node.end_byte(),
            rep,
            cop.name(),
        ) {
            diag.corrected = true;
        }
    }
    diagnostics.push(diag);
}

fn attr_replacement(kind: &str, name: &str) -> Option<String> {
    let attr_name = name.trim_end_matches('=');
    match kind {
        "reader" if !name.ends_with('?') => Some(format!("attr_reader :{attr_name}")),
        "writer" => Some(format!("attr_writer :{attr_name}")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(TrivialAccessors, "cops/style/trivial_accessors");
}
