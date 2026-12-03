//! Style/ClassAndModuleChildren heuristic.
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;
use tree_sitter::Node;

/// Why a class/module definition violates the enforced style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassModuleStyleHit {
    PreferNested,
    PreferCompact,
}

pub fn class_and_module_children_hit(
    _source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<ClassModuleStyleHit> {
    if !matches!(node.kind(), "class" | "module") {
        return None;
    }
    if enclosed_in_class_or_module(node) {
        return None;
    }
    let style = style_for(node, config);
    if node.kind() == "class" && node.child_by_field_name("superclass").is_some() && style != "nested"
    {
        return None;
    }
    match style {
        "nested" => nested_hit(node),
        "compact" => compact_hit(node),
        _ => None,
    }
}

#[allow(dead_code)]
pub fn matches_class_and_module_children(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> bool {
    class_and_module_children_hit(source, node, config).is_some()
}

fn style_for<'a>(node: Node<'_>, config: &'a CopConfig) -> &'a str {
    let key = if node.kind() == "class" {
        "EnforcedStyleForClasses"
    } else {
        "EnforcedStyleForModules"
    };
    let specific = config.get_str(key, "");
    if specific.is_empty() || specific == "~" || specific == "null" {
        config.get_str("EnforcedStyle", "nested")
    } else {
        specific
    }
}

fn nested_hit(node: Node<'_>) -> Option<ClassModuleStyleHit> {
    let name = node.child_by_field_name("name")?;
    if !compact_name(name) {
        return None;
    }
    Some(ClassModuleStyleHit::PreferNested)
}

fn compact_hit(node: Node<'_>) -> Option<ClassModuleStyleHit> {
    let body = node.child_by_field_name("body")?;
    if sole_class_or_module(body).is_none() {
        return None;
    }
    Some(ClassModuleStyleHit::PreferCompact)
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

fn compact_name(name: Node<'_>) -> bool {
    if name.kind() != "scope_resolution" || single_cbase(name) {
        return false;
    }
    const_namespace(name.child_by_field_name("scope"))
}

fn single_cbase(name: Node<'_>) -> bool {
    name.child_by_field_name("scope").is_none()
}

fn enclosed_in_class_or_module(node: Node<'_>) -> bool {
    let mut p = node.parent();
    while let Some(n) = p {
        if matches!(n.kind(), "class" | "module") {
            return true;
        }
        if matches!(n.kind(), "program" | "method" | "singleton_method") {
            break;
        }
        p = n.parent();
    }
    false
}

fn const_namespace(node: Option<Node<'_>>) -> bool {
    let Some(node) = node else {
        return true;
    };
    match node.kind() {
        "constant" => true,
        "scope_resolution" => {
            const_namespace(node.child_by_field_name("scope"))
                && node
                    .child_by_field_name("name")
                    .is_some_and(|n| n.kind() == "constant")
        }
        _ => false,
    }
}
