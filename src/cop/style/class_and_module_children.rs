//! Style/ClassAndModuleChildren — nested vs compact namespace definitions.

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ClassAndModuleChildren;

const NESTED_MSG: &str = "Use nested module/class definitions instead of compact style.";
const COMPACT_MSG: &str = "Use compact module/class definition instead of nested style.";

impl Cop for ClassAndModuleChildren {
    fn name(&self) -> &'static str {
        "Style/ClassAndModuleChildren"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class", "module"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let style = style_for(node, config);
        if node.kind() == "class" && has_superclass(node) && style != "nested" {
            return;
        }
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        // RuboCop: skip `::Foo` (namespace is cbase).
        if single_cbase(name) {
            return;
        }
        if !const_namespace(name) {
            return;
        }
        if inside_class_or_module(node) {
            return;
        }
        match style {
            "nested" if compact_name(name) => report(self, source, name, NESTED_MSG, diagnostics),
            "compact" if needs_compacting(node) => {
                report(self, source, name, COMPACT_MSG, diagnostics)
            }
            _ => {}
        }
    }
}

fn style_for<'a>(node: Node<'_>, config: &'a CopConfig) -> &'a str {
    let key = if node.kind() == "class" {
        "EnforcedStyleForClasses"
    } else {
        "EnforcedStyleForModules"
    };
    let specific = config.get_str(key, "");
    if specific.is_empty() {
        config.get_str("EnforcedStyle", "nested")
    } else {
        specific
    }
}

fn has_superclass(node: Node<'_>) -> bool {
    node.child_by_field_name("superclass").is_some()
}

/// True when this definition sits inside another class/module (RuboCop parent check).
fn inside_class_or_module(node: Node<'_>) -> bool {
    let mut parent = node.parent();
    while let Some(p) = parent {
        if matches!(p.kind(), "class" | "module") {
            return true;
        }
        if p.kind() == "program" {
            break;
        }
        parent = p.parent();
    }
    false
}

fn const_namespace(name: Node<'_>) -> bool {
    match name.kind() {
        "constant" => true,
        "scope_resolution" => name.child_by_field_name("scope").is_none_or(const_namespace),
        _ => false,
    }
}

fn single_cbase(name: Node<'_>) -> bool {
    name.kind() == "scope_resolution" && name.child_by_field_name("scope").is_none()
}

fn compact_name(name: Node<'_>) -> bool {
    name.kind() == "scope_resolution" && !single_cbase(name)
}

fn needs_compacting(node: Node<'_>) -> bool {
    let Some(body) = node.child_by_field_name("body") else {
        return false;
    };
    sole_class_or_module(body).is_some()
}

fn sole_class_or_module(body: Node<'_>) -> Option<Node<'_>> {
    match body.kind() {
        "class" | "module" => Some(body),
        "body_statement" => {
            let mut cur = body.walk();
            let kids: Vec<_> = body.named_children(&mut cur).collect();
            match kids.as_slice() {
                [only] if matches!(only.kind(), "class" | "module") => Some(*only),
                _ => None,
            }
        }
        _ => None,
    }
}

fn report(
    cop: &ClassAndModuleChildren,
    source: &SourceFile,
    name: Node<'_>,
    msg: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(name.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg.to_string());
    diag.highlight_length = name.end_byte() - name.start_byte();
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        ClassAndModuleChildren,
        "cops/style/class_and_module_children"
    );
}
