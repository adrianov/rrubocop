//! Rails/Inquiry — flag Active Support's `String#inquiry` / `Array#inquiry`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct Inquiry;

const MSG: &str = "Prefer Ruby's comparison operators over Active Support's `inquiry`.";

const LITERAL_ARRAY_KINDS: [&str; 3] = ["array", "string_array", "symbol_array"];
fn literal_receiver(receiver: Node<'_>) -> bool {
    let kind = receiver.kind();
    kind == "string" || LITERAL_ARRAY_KINDS.contains(&kind)
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit> {
    if call_method_name(source, node) != Some(b"inquiry") {
        return None;
    }
    if !argument_nodes(node).is_empty() {
        return None;
    }
    let receiver = call_receiver(node)?;
    if !literal_receiver(receiver) {
        return None;
    }
    let selector = method_node(node)?;
    Some(Hit::new(
        selector.start_byte(),
        selector.end_byte(),
        MSG.to_string(),
    ))
}

impl Cop for Inquiry {
    fn name(&self) -> &'static str {
        "Rails/Inquiry"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"inquiry"]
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
    crate::cop_fixture_tests!(Inquiry, "cops/rails/inquiry");
}
