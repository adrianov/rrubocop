//! Rails/ActiveRecordOverride — don't override save/create/update/destroy; use callbacks.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ActiveRecordOverride;

const BAD: &[&[u8]] = &[b"create", b"destroy", b"save", b"update"];
const AR: &[&str] = &[
    "ApplicationRecord",
    "ActiveModel::Base",
    "ActiveRecord::Base",
];

fn method_name<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    if node.kind() != "method" {
        return None;
    }
    node.child_by_field_name("name")
        .map(|n| node_bytes(source, n))
}

fn has_zsuper(node: Node<'_>) -> bool {
    if node.kind() == "super" {
        // bare `super` / `super()` — tree-sitter uses `super` without args as zsuper-like
        return node.named_child_count() == 0;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur).any(has_zsuper)
}

fn superclass_name(source: &SourceFile, class_node: Node<'_>) -> Option<String> {
    let sc = class_node.child_by_field_name("superclass")?;
    let mut cur = sc.walk();
    let expr = sc.named_children(&mut cur).next()?;
    Some(
        node_text(source, expr)
            .trim()
            .trim_start_matches("::")
            .to_string(),
    )
}

fn parent_ar_class(source: &SourceFile, node: Node<'_>) -> bool {
    let mut p = node.parent();
    while let Some(n) = p {
        if n.kind() == "class" {
            return superclass_name(source, n).is_some_and(|s| AR.contains(&s.as_str()));
        }
        p = n.parent();
    }
    false
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let name = method_name(source, node)?;
    if !BAD.contains(&name) || !parent_ar_class(source, node) || !has_zsuper(node) {
        return None;
    }
    let bad = std::str::from_utf8(name).unwrap_or("save");
    Some(Hit::node(
        node,
        format!(
            "Use `before_{bad}`, `around_{bad}`, or `after_{bad}` callbacks instead of overriding the Active Record method `{bad}`."
        ),
    ))
}

impl Cop for ActiveRecordOverride {
    fn name(&self) -> &'static str {
        "Rails/ActiveRecordOverride"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method"]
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
    crate::cop_fixture_tests!(ActiveRecordOverride, "cops/rails/active_record_override");
}
