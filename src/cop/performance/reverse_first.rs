//! Performance/ReverseFirst — `last` instead of `reverse.first`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{dot, emit_opt, Hit};

pub struct ReverseFirst;

fn reverse_recv<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    (call_method_name(source, node) == Some(b"first")).then_some(())?;
    let recv = call_receiver(node)?;
    (call_method_name(source, recv) == Some(b"reverse") && argument_nodes(recv).is_empty())
        .then_some(recv)
}

fn good_first(source: &SourceFile, node: Node<'_>, args: &[Node<'_>]) -> Option<String> {
    match args {
        [] => Some("last".into()),
        [n] => Some(format!(
            "last({}){}reverse",
            node_text(source, *n),
            dot(source, node)
        )),
        _ => None,
    }
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let recv = reverse_recv(source, node)?;
    let args = argument_nodes(node);
    let start = method_node(recv)?.start_byte();
    let good = good_first(source, node, &args)?;
    let bad = node_text_range(source, start, node.end_byte());
    Some(
        Hit::new(start, node.end_byte(), format!("Use `{good}` instead of `{bad}`."))
            .edit(start, node.end_byte(), good),
    )
}

fn node_text_range(source: &SourceFile, start: usize, end: usize) -> String {
    String::from_utf8_lossy(&source.as_bytes()[start..end]).into_owned()
}

impl Cop for ReverseFirst {
    fn name(&self) -> &'static str {
        "Performance/ReverseFirst"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"first"]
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
    crate::cop_fixture_tests!(ReverseFirst, "cops/performance/reverse_first");
}
