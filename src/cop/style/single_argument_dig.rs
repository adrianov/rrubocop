//! Style/SingleArgumentDig — `x.dig(k)` with a single key is `x[k]`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SingleArgumentDig;

/// Argument types the reference cop ignores (`IGNORED_ARGUMENT_TYPES`
/// plus splat/forwarded shapes it never captures).
fn ignored_argument(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "block_argument"
            | "splat_argument"
            | "hash_splat_argument"
            | "hash"
            | "pair"
            | "forward_argument"
    )
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if call_method_name(source, node)? != b"dig" {
        return None;
    }
    let receiver = call_receiver(node)?;
    let args = argument_nodes(node);
    let [arg] = args.as_slice() else {
        return None;
    };
    if ignored_argument(*arg) {
        return None;
    }
    Some((receiver, *arg))
}

/// Call span without an attached block: ends at the last non-block part
/// (the closing paren), never at the gap before the block body.
fn call_span_end(source: &SourceFile, node: Node<'_>) -> usize {
    let mut cur = node.walk();
    let mut end = node.end_byte();
    for child in node.children(&mut cur) {
        if child.is_named() && !matches!(child.kind(), "block" | "do_block") {
            end = child.end_byte();
        }
    }
    let _ = source;
    end
}

fn node_text_lossy(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

fn dig_replacement(source: &SourceFile, receiver: Node<'_>, arg: Node<'_>) -> String {
    format!(
        "{}[{}]",
        node_text_lossy(source, receiver),
        node_text_lossy(source, arg)
    )
}

fn dig_offense(
    cop: &SingleArgumentDig,
    source: &SourceFile,
    node: Node<'_>,
    span_end: usize,
    receiver: Node<'_>,
    arg: Node<'_>,
) -> Diagnostic {
    let original =
        String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..span_end]).into_owned();
    let msg = format!(
        "Use `{receiver}[{arg}]` instead of `{original}`.",
        receiver = node_text_lossy(source, receiver),
        arg = node_text_lossy(source, arg)
    );
    let (line, col) = source.offset_to_line_col(node.start_byte());
    cop.diagnostic(source, line, col, msg)
}

impl Cop for SingleArgumentDig {
    fn name(&self) -> &'static str {
        "Style/SingleArgumentDig"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"dig"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        // Reference registers on `send` only; `&.dig` (csend) is ignored.
        if crate::cop::shared::call_safe_navigation(node) {
            return;
        }
        let Some((receiver, arg)) = offense(source, node) else {
            return;
        };
        let span_end = call_span_end(source, node);
        let mut diag = dig_offense(self, source, node, span_end, receiver, arg);
        diag.highlight_length = span_end - node.start_byte();
        if let Some(corr) = corrections.as_deref_mut() {
            corr.push(Correction {
                start: node.start_byte(),
                end: span_end,
                replacement: dig_replacement(source, receiver, arg),
                cop_name: self.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SingleArgumentDig, "cops/style/single_argument_dig");
}
