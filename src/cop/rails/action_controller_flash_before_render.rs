//! Rails/ActionControllerFlashBeforeRender — use `flash.now` before `render`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ActionControllerFlashBeforeRender;

const MSG: &str = "Use `flash.now` before `render`.";

const IF_KINDS: &[&str] = &["if", "elsif", "unless"];

/// Full constant path text with leading `::` trimmed (`ActionController::Base`).
fn const_path<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a str> {
    let text = std::str::from_utf8(node_bytes(source, node)).ok()?;
    let trimmed = text.trim_start_matches("::");
    // A bare constant is only itself; scope_resolution text is the full path.
    Some(trimmed)
}

fn inherits_controller_base(source: &SourceFile, class_node: Node<'_>) -> bool {
    let Some(superclass) = class_node.child_by_field_name("superclass") else {
        return false;
    };
    // superclass wraps `< expr`; the expression is its first named child.
    let Some(expr) = superclass.named_child(0) else {
        return false;
    };
    let Some(path) = const_path(source, expr) else {
        return false;
    };
    matches!(path, "ApplicationController" | "ActionController::Base")
}

/// Bare method call with no receiver: `(call method: NAME)`.
fn is_bare_call(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    node.kind() == "call"
        && node.child_by_field_name("receiver").is_none()
        && call_method_name(source, node) == Some(name)
}

/// Bare `flash` lvar/reference (parses as identifier, not a call).
fn is_flash_identifier(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "identifier" && node_bytes(source, node) == b"flash"
}

/// Named children of `node` that come after `child`.
fn right_siblings(node: Node<'_>) -> Vec<Node<'_>> {
    let Some(parent) = node.parent() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut seen = false;
    for i in 0..parent.child_count() {
        let Some(child) = parent.child(i as u32) else {
            continue;
        };
        if child.id() == node.id() {
            seen = true;
        } else if seen && child.is_named() {
            out.push(child);
        }
    }
    out
}

fn nearest_ancestor<'a>(node: Node<'a>, kinds: &[&str]) -> Option<Node<'a>> {
    let mut cur = node.parent()?;
    loop {
        if kinds.contains(&cur.kind()) {
            return Some(cur);
        }
        cur = cur.parent()?;
    }
}

/// `return redirect_to :index` unwraps to the inner call.
fn unwrapped<'a>(node: Node<'a>) -> Node<'a> {
    if node.kind() == "return" {
        if let Some(inner) = node.named_child(0) {
            return inner;
        }
    }
    node
}

fn has_redirect_to(source: &SourceFile, siblings: &[Node<'_>]) -> bool {
    siblings.iter().any(|s| {
        let s = unwrapped(*s);
        is_bare_call(source, s, b"redirect_to")
    })
}

fn has_render(source: &SourceFile, siblings: &[Node<'_>]) -> bool {
    siblings.iter().any(|s| is_bare_call(source, *s, b"render"))
}

/// The `assignment` statement whose `flash[...]` element-reference target is `flash_node`.
fn flash_assignment<'a>(flash_node: Node<'a>) -> Option<Node<'a>> {
    let element_ref = flash_node.parent()?;
    if element_ref.kind() != "element_reference" {
        return None;
    }
    if element_ref.child_by_field_name("object")?.id() != flash_node.id() {
        return None;
    }
    let parent = element_ref.parent()?;
    if parent.kind() != "assignment" {
        return None;
    }
    parent
        .child_by_field_name("left")
        .is_some_and(|l| l.id() == element_ref.id())
        .then_some(parent)
}

/// True when a `render` follows the flash assignment (per the reference logic).
fn followed_by_render(source: &SourceFile, assignment: Node<'_>) -> bool {
    if let Some(branch) = nearest_ancestor(assignment, &[IF_KINDS, &["rescue"]].concat().as_slice())
    {
        if has_redirect_to(source, &right_siblings(assignment)) {
            return false;
        }
        has_render(source, &right_siblings(branch))
    } else {
        let siblings = right_siblings(assignment);
        siblings.is_empty() || has_render(source, &siblings)
    }
}

fn inside_method_or_block(node: Node<'_>) -> bool {
    let mut cur = match node.parent() {
        Some(p) => p,
        None => return false,
    };
    loop {
        match cur.kind() {
            "method" | "singleton_method" | "block" | "do_block" => return true,
            "class" | "module" => return false,
            _ => {}
        }
        match cur.parent() {
            Some(p) => cur = p,
            None => return false,
        }
    }
}

fn inside_controller(source: &SourceFile, node: Node<'_>) -> bool {
    inside_method_or_block(node)
        && nearest_ancestor(node, &["class"])
            .is_some_and(|class| inherits_controller_base(source, class))
}

fn check_flash(
    cop: &ActionControllerFlashBeforeRender,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if !is_flash_identifier(source, node) {
        return;
    }
    let flaggable = flash_assignment(node).is_some_and(|assignment| {
        followed_by_render(source, assignment) && inside_controller(source, node)
    });
    if !flaggable {
        return;
    }
    emit_opt(
        cop,
        source,
        Some(
            Hit::node(node, MSG.to_string())
                .edit(node.start_byte(), node.end_byte(), "flash.now"),
        ),
        diagnostics,
        corrections,
    );
}

impl Cop for ActionControllerFlashBeforeRender {
    fn name(&self) -> &'static str {
        "Rails/ActionControllerFlashBeforeRender"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["identifier"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_flash(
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
    crate::cop_fixture_tests!(
        ActionControllerFlashBeforeRender,
        "cops/rails/action_controller_flash_before_render"
    );
}
