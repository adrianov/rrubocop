//! Rails/DuplicateAssociation — don't define an association twice in a model.

use std::collections::HashMap;

use tree_sitter::Node;

use super::util::{Hit, emit};
use crate::cop::shared::{call_method_name, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

mod parts;

use parts::{
    association_parts, body_children, class_name_option, is_active_record_superclass,
};

pub struct DuplicateAssociation;

const MSG: &str =
    "Association `{name}` is defined multiple times. Don't repeat associations.";
const MSG_CLASS_NAME: &str =
    "Association `class_name: {name}` is defined multiple times. Don't repeat associations.";

fn range_by_whole_lines(source: &SourceFile, node: Node<'_>) -> (usize, usize) {
    let (start_line, _) = source.offset_to_line_col(node.start_byte());
    let (end_line, _) =
        source.offset_to_line_col(node.end_byte().saturating_sub(1).max(node.start_byte()));
    (
        source.line_start(start_line).unwrap_or(node.start_byte()),
        source
            .line_start(end_line + 1)
            .unwrap_or_else(|| source.as_bytes().len()),
    )
}

fn register_offense(
    cop: &DuplicateAssociation,
    source: &SourceFile,
    nodes: &[Node<'_>],
    name: &str,
    template: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let msg = template.replace("{name}", name);
    let last_source = node_text(source, *nodes.last().unwrap());
    for (index, node) in nodes.iter().enumerate() {
        let hit = duplicate_hit(source, *node, index, &msg, &last_source);
        emit(cop, source, hit, diagnostics, corrections);
    }
}

/// First duplicate keeps the line (rewritten to the last source); later ones are removed.
fn duplicate_hit(
    source: &SourceFile,
    node: Node<'_>,
    index: usize,
    msg: &str,
    last_source: &str,
) -> Hit {
    if index == 0 {
        Hit::node(node, msg.to_string())
            .edit(node.start_byte(), node.end_byte(), last_source.to_string())
    } else {
        let (start, end) = range_by_whole_lines(source, node);
        Hit::node(node, msg.to_string()).edit(start, end, "")
    }
}

/// Report each duplicated association name in sorted order.
fn emit_name_offenses(
    cop: &DuplicateAssociation,
    source: &SourceFile,
    associations: &[(Node<'_>, String, Vec<Node<'_>>)],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let mut by_name: HashMap<String, Vec<Node<'_>>> = HashMap::new();
    for (node, name, _) in associations {
        by_name.entry(name.clone()).or_default().push(*node);
    }
    let mut names: Vec<String> = by_name.keys().cloned().collect();
    names.sort();
    for name in names {
        for node in duplicated(&by_name, &name) {
            emit(
                cop,
                source,
                Hit::node(node, MSG.replace("{name}", &name)),
                diagnostics,
                corrections,
            );
        }
    }
}

/// `class_name:` option groups for non-`belongs_to` associations.
fn class_name_groups<'a>(
    source: &'a SourceFile,
    associations: &[(Node<'a>, String, Vec<Node<'a>>)],
) -> HashMap<String, Vec<Node<'a>>> {
    let mut by_class_name: HashMap<String, Vec<Node<'a>>> = HashMap::new();
    for (node, _, rest) in associations {
        if call_method_name(source, *node) == Some(b"belongs_to") {
            continue;
        }
        if let Some(class_name) = class_name_option(source, rest) {
            by_class_name.entry(class_name).or_default().push(*node);
        }
    }
    by_class_name
}

fn check_class(
    cop: &DuplicateAssociation,
    source: &SourceFile,
    class_node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if !is_active_record_superclass(source, class_node) {
        return;
    }
    let associations: Vec<(Node<'_>, String, Vec<Node<'_>>)> = body_children(class_node)
        .into_iter()
        .filter_map(|node| {
            association_parts(source, node).map(|(name, rest)| (node, name, rest))
        })
        .collect();
    emit_name_offenses(cop, source, &associations, diagnostics, corrections);
    let by_class_name = class_name_groups(source, &associations);
    emit_class_name_offenses(cop, source, &by_class_name, diagnostics, corrections);
}

/// Nodes whose key appears more than once.
fn duplicated<'a>(groups: &HashMap<String, Vec<Node<'a>>>, key: &str) -> Vec<Node<'a>> {
    match groups.get(key) {
        Some(nodes) if nodes.len() > 1 => nodes.clone(),
        _ => Vec::new(),
    }
}

/// Whole-line remove of repeated `class_name:` associations.
fn emit_class_name_offenses(
    cop: &DuplicateAssociation,
    source: &SourceFile,
    by_class_name: &HashMap<String, Vec<Node<'_>>>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let mut class_names: Vec<String> = by_class_name.keys().cloned().collect();
    class_names.sort();
    for class_name in class_names {
        let nodes = &by_class_name[&class_name];
        if nodes.len() > 1 {
            register_offense(
                cop,
                source,
                nodes,
                &class_name,
                MSG_CLASS_NAME,
                diagnostics,
                corrections,
            );
        }
    }
}

impl Cop for DuplicateAssociation {
    fn name(&self) -> &'static str {
        "Rails/DuplicateAssociation"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_class(
            self,
            source,
            node,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DuplicateAssociation, "cops/rails/duplicate_association");
}
