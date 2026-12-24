//! Performance/AncestorsInclude — `<=` instead of `ancestors.include?`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_bytes, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{emit_opt, Hit};

pub struct AncestorsInclude;

fn ancestors_recv(source: &SourceFile, recv: Node<'_>) -> Option<bool> {
    if recv.kind() == "identifier" && node_bytes(source, recv) == b"ancestors" {
        return Some(true);
    }
    let ok = call_method_name(source, recv) == Some(b"ancestors") && argument_nodes(recv).is_empty();
    ok.then_some(false)
}

fn subclass_of<'a>(recv: Node<'a>, bare: bool) -> Option<Option<Node<'a>>> {
    if bare {
        return Some(None);
    }
    let subclass = call_receiver(recv);
    if subclass.is_some_and(|s| !matches!(s.kind(), "constant" | "scope_resolution")) {
        return None;
    }
    Some(subclass)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    (call_method_name(source, node) == Some(b"include?")).then_some(())?;
    let recv = call_receiver(node)?;
    let bare = ancestors_recv(source, recv)?;
    let args = argument_nodes(node);
    let [klass] = args.as_slice() else {
        return None;
    };
    ancestors_hit(source, node, recv, bare, *klass, subclass_of(recv, bare)?)
}

fn ancestors_hit(
    source: &SourceFile,
    node: Node<'_>,
    recv: Node<'_>,
    bare: bool,
    klass: Node<'_>,
    subclass: Option<Node<'_>>,
) -> Option<Hit> {
    let replacement = format!(
        "{} <= {}",
        subclass_text(source, subclass),
        node_text(source, klass)
    );
    Some(
        Hit::new(
            ancestors_start(recv, bare)?,
            method_node(node)?.end_byte(),
            "Use `<=` instead of `ancestors.include?`.".into(),
        )
        .edit(node.start_byte(), node.end_byte(), replacement),
    )
}

fn ancestors_start(recv: Node<'_>, bare: bool) -> Option<usize> {
    if bare {
        Some(recv.start_byte())
    } else {
        Some(method_node(recv)?.start_byte())
    }
}

fn subclass_text(source: &SourceFile, subclass: Option<Node<'_>>) -> String {
    subclass
        .map(|s| node_text(source, s))
        .unwrap_or_else(|| "self".into())
}

impl Cop for AncestorsInclude {
    fn name(&self) -> &'static str {
        "Performance/AncestorsInclude"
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
        &[b"include?"]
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
    crate::cop_fixture_tests!(AncestorsInclude, "cops/performance/ancestors_include");
}
