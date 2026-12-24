//! Performance/ConcurrentMonotonicTime — `Process.clock_gettime` instead of `Concurrent.monotonic_time`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{emit_opt, Hit};

pub struct ConcurrentMonotonicTime;

fn concurrent_recv(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(recv) = call_receiver(node) else {
        return false;
    };
    match recv.kind() {
        "constant" => node_bytes(source, recv) == b"Concurrent",
        "scope_resolution" => {
            recv.child_by_field_name("name")
                .is_some_and(|n| node_bytes(source, n) == b"Concurrent")
                && recv.child_by_field_name("scope").is_none()
        }
        _ => false,
    }
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if call_method_name(source, node) != Some(b"monotonic_time") || !concurrent_recv(source, node) {
        return None;
    }
    let prefer = prefer_call(source, node);
    let msg = format!("Use `{prefer}` instead of `{}`.", node_text(source, node));
    Some(Hit::node(node, msg).edit(node.start_byte(), node.end_byte(), prefer))
}

fn prefer_call(source: &SourceFile, node: Node<'_>) -> String {
    let unit = argument_nodes(node)
        .first()
        .map(|a| format!(", {}", node_text(source, *a)))
        .unwrap_or_default();
    format!("Process.clock_gettime(Process::CLOCK_MONOTONIC{unit})")
}

impl Cop for ConcurrentMonotonicTime {
    fn name(&self) -> &'static str {
        "Performance/ConcurrentMonotonicTime"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"monotonic_time"]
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
    crate::cop_fixture_tests!(
        ConcurrentMonotonicTime,
        "cops/performance/concurrent_monotonic_time"
    );
}
