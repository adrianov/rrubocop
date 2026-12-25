//! Style/RedundantFileExtensionInRequire — flag `.rb` extensions in `require`/`require_relative`.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_file_extension_in_require.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantFileExtensionInRequire;

const MSG: &str = "Redundant `.rb` file extension detected.";

fn plain_string_content(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    if node.kind() != "string" {
        return None;
    }
    let mut body = Vec::new();
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if child.kind() == "string_content" {
            body.extend_from_slice(crate::cop::shared::node_bytes(source, child));
        } else if child.is_named() {
            return None; // interpolation / escape sequences: not a plain string
        }
    }
    Some(body)
}

fn detect<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, usize)> {
    match call_method_name(source, node)? {
        b"require" | b"require_relative" => {}
        _ => return None,
    }
    if call_receiver(node).is_some() {
        return None;
    }
    let args = argument_nodes(node);
    let [arg] = args.as_slice() else {
        return None;
    };
    rb_extension_span(source, *arg).map(|start| (*arg, start))
}

/// Start of a trailing `.rb` in a plain string argument.
fn rb_extension_span(source: &SourceFile, arg: Node<'_>) -> Option<usize> {
    let value = plain_string_content(source, arg)?;
    if !value.ends_with(b".rb") {
        return None;
    }
    let end = arg.end_byte();
    end.checked_sub(4)
}

impl Cop for RedundantFileExtensionInRequire {
    fn name(&self) -> &'static str {
        "Style/RedundantFileExtensionInRequire"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"require", b"require_relative"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((_arg, start)) = detect(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        diag.highlight_length = 3;
        if push_replace(&mut corrections, start, start + 3, "", self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RedundantFileExtensionInRequire,
        "cops/style/redundant_file_extension_in_require"
    );
}
