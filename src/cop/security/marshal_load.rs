//! Security/MarshalLoad — avoid `Marshal.load` / `Marshal.restore`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, is_const_named, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MarshalLoad;

impl Cop for MarshalLoad {
    fn name(&self) -> &'static str {
        "Security/MarshalLoad"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"load", b"restore"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(method) = call_method_name(source, node) else {
            return;
        };
        if method != b"load" && method != b"restore" {
            return;
        }
        let Some(recv) = call_receiver(node) else {
            return;
        };
        if !is_const_named(source, recv, b"Marshal") || wraps_marshal_dump(source, node) {
            return;
        }
        let method_str = std::str::from_utf8(method).unwrap_or("load");
        let meth = method_node(node).unwrap_or(node);
        let (line, column) = source.offset_to_line_col(meth.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            column,
            format!("Avoid using `Marshal.{method_str}`."),
        ));
    }
}

/// True when any argument is a `Marshal.dump(...)` call (deep-copy idiom).
fn wraps_marshal_dump(source: &SourceFile, node: Node<'_>) -> bool {
    for arg in crate::cop::shared::argument_nodes(node) {
        if is_marshal_dump(source, arg) {
            return true;
        }
    }
    false
}

fn is_marshal_dump(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"dump")
        && call_receiver(node)
            .is_some_and(|recv| is_const_named(source, recv, b"Marshal"))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MarshalLoad, "cops/security/marshal_load");
}
