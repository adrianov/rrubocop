//! Rails/Validation — prefer `validates :x, presence: true` over `validates_presence_of`.

mod macros;
mod replace;

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use macros::{is_old_macro, preferred};
use replace::autocorrect_edits;

pub struct Validation;

fn old_macro_call<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a str> {
    let method = call_method_name(source, node)?;
    if call_receiver(node).is_some() || !is_old_macro(method) {
        return None;
    }
    if argument_nodes(node).is_empty() {
        return None;
    }
    std::str::from_utf8(method).ok()
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let current = old_macro_call(source, node)?;
    let prefer = preferred(current);
    let meth = method_node(node).unwrap_or(node);
    let mut hit = Hit::new(
        meth.start_byte(),
        meth.end_byte(),
        format!("Prefer the new style validations `{prefer}` over `{current}`."),
    );
    hit.edits = autocorrect_edits(source, node, meth, current);
    Some(hit)
}

impl Cop for Validation {
    fn name(&self) -> &'static str {
        "Rails/Validation"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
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
    crate::cop_fixture_tests!(Validation, "cops/rails/validation");
}
