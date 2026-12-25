//! Rails/MailerName — mailer classes must end with the `Mailer` suffix.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MailerName;

const MSG: &str = "Mailer should end with `Mailer` suffix.";

fn text_of<'a>(source: &'a SourceFile, node: Node<'a>) -> &'a str {
    std::str::from_utf8(node_bytes(source, node)).unwrap_or("")
}

/// First segment of a scope chain: `Foo::Bar` → `Foo`; bare const → itself.
fn root_segment<'a>(source: &'a SourceFile, mut node: Node<'a>) -> Option<&'a str> {
    loop {
        match node.kind() {
            "scope_resolution" => {
                let scope = node.child_by_field_name("scope")?;
                if scope.kind() == "scope_resolution" {
                    node = scope;
                } else {
                    return Some(text_of(source, scope));
                }
            }
            "constant" => return Some(text_of(source, node)),
            _ => return None,
        }
    }
}

/// `ActionMailer::Base` / `::ActionMailer::Base` — name Base, root ActionMailer.
fn action_mailer_base(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "scope_resolution" {
        return false;
    }
    let name = match node.child_by_field_name("name") {
        Some(n) => text_of(source, n),
        None => return false,
    };
    name == "Base"
        && root_segment(source, node)
            .map(|root| root == "ActionMailer")
            .unwrap_or(false)
}

/// `ApplicationMailer` bare constant only.
fn application_mailer(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "constant"
        && text_of(source, node) == "ApplicationMailer"
        && node
            .parent()
            .map(|p| p.kind() != "scope_resolution")
            .unwrap_or(true)
}

/// Bare or cbase-rooted constant with the given final name (`Class`, `::Class`).
fn root_const_named(source: &SourceFile, node: Node<'_>, name: &str) -> bool {
    match node.kind() {
        "constant" => {
            text_of(source, node) == name
                && node.parent().map(|p| p.kind() != "scope_resolution").unwrap_or(true)
        }
        "scope_resolution" => {
            let mut cur = node.walk();
            let kids: Vec<Node<'_>> = node.children(&mut cur).collect();
            kids.len() == 2
                && kids[0].kind() == "::"
                && text_of(source, kids[1]) == name
        }
        _ => false,
    }
}

fn mailer_base_class(source: &SourceFile, node: Node<'_>) -> bool {
    action_mailer_base(source, node) || application_mailer(source, node)
}

/// First named child of the `superclass` wrapper (the constant node).
fn superclass_const<'a>(superclass: Node<'a>) -> Option<Node<'a>> {
    let mut cur = superclass.walk();
    superclass.children(&mut cur).find(|c| c.is_named())
}

/// Name node of a class definition (`constant` or `scope_resolution`).
fn class_name_node<'a>(class: Node<'a>) -> Option<Node<'a>> {
    class.child_by_field_name("name")
}

fn last_segment<'a>(source: &'a SourceFile, node: Node<'a>) -> &'a str {
    match node.kind() {
        "scope_resolution" => node
            .child_by_field_name("name")
            .map(|n| text_of(source, n))
            .unwrap_or_else(|| text_of(source, node)),
        _ => text_of(source, node),
    }
}

/// `Mailer`-suffixed replacement name, unless it already ends with the suffix.
fn mailer_replacement(source: &SourceFile, name_node: Node<'_>) -> Option<String> {
    if text_of(source, name_node).ends_with("Mailer") {
        return None;
    }
    Some(format!("{}Mailer", last_segment(source, name_node)))
}

fn class_offense<'a>(source: &'a SourceFile, class: Node<'a>) -> Option<Hit> {
    let superclass = class.child_by_field_name("superclass")?;
    let base = superclass_const(superclass)?;
    if !mailer_base_class(source, base) {
        return None;
    }
    let name_node = class_name_node(class)?;
    let repl = mailer_replacement(source, name_node)?;
    Some(
        Hit::node(name_node, MSG.to_string())
            .edit(name_node.start_byte(), name_node.end_byte(), repl),
    )
}

/// Left side of `Foo = Class.new(...)`: bare constant or scope name node.
fn assigned_const_name<'a>(assignment: Node<'a>) -> Option<Node<'a>> {
    if assignment.kind() != "assignment" {
        return None;
    }
    let left = assignment.child_by_field_name("left")?;
    match left.kind() {
        "constant" => Some(left),
        "scope_resolution" => left.child_by_field_name("name"),
        _ => None,
    }
}

/// `Class.new(<mailer base>)` call whose result is assigned to a constant.
fn assigned_class_new_mailer<'a>(source: &'a SourceFile, call: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, call) != Some(b"new") {
        return None;
    }
    let recv = call_receiver(call)?;
    if !root_const_named(source, recv, "Class") {
        return None;
    }
    let args = argument_nodes(call);
    if args.len() != 1 || !mailer_base_class(source, args[0]) {
        return None;
    }
    Some(call)
}

/// `User = Class.new(ActionMailer::Base)` — assigned constant name node.
fn class_new_offense<'a>(source: &'a SourceFile, call: Node<'a>) -> Option<Hit> {
    let call = assigned_class_new_mailer(source, call)?;
    let name_node = assigned_const_name(call.parent()?)?;
    let repl = mailer_replacement(source, name_node)?;
    Some(
        Hit::new(name_node.start_byte(), name_node.end_byte(), MSG.to_string())
            .edit(name_node.start_byte(), name_node.end_byte(), repl),
    )
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit> {
    if node.kind() == "class" {
        return class_offense(source, node);
    }
    class_new_offense(source, node)
}

impl Cop for MailerName {
    fn name(&self) -> &'static str {
        "Rails/MailerName"
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/app/mailers/**/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class", "call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"new"]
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
    crate::cop_fixture_tests!(MailerName, "cops/rails/mailer_name");
}
