//! Rails/I18nLocaleAssignment — `I18n.with_locale` over `I18n.locale =`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, is_const_named, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct I18nLocaleAssignment;

const MSG: &str = "Use `I18n.with_locale` with block instead of `I18n.locale=`.";

/// `I18n` bare or `::I18n` — but not `Foo::I18n`.
fn i18n_const(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "constant" => {
            is_const_named(source, node, b"I18n")
                && node.parent().map(|p| p.kind() != "scope_resolution").unwrap_or(true)
        }
        "scope_resolution" => {
            let mut cur = node.walk();
            let kids: Vec<Node<'_>> = node.children(&mut cur).collect();
            kids.len() == 2 && kids[0].kind() == "::" && is_const_named(source, kids[1], b"I18n")
        }
        _ => false,
    }
}

/// The plain `=` anon token (assignment nodes carry no field for it).
fn assign_operator<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named() && node_bytes(source, *c) == b"=")
}

fn locale_assignment<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let left = node.child_by_field_name("left")?;
    assign_operator(source, node)?;
    let receiver = crate::cop::shared::call_receiver(left)?;
    if !i18n_const(source, receiver) || call_method_name(source, left) != Some(b"locale") {
        return None;
    }
    Some(left)
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit> {
    locale_assignment(source, node)?;
    Some(Hit::node(node, MSG.to_string()))
}

impl Cop for I18nLocaleAssignment {
    fn name(&self) -> &'static str {
        "Rails/I18nLocaleAssignment"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["spec/**/*.rb", "test/**/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment"]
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
    crate::cop_fixture_tests!(I18nLocaleAssignment, "cops/rails/i18n_locale_assignment");
}
