//! Style/DateTime — prefer `Time` over `DateTime`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct DateTime;

const CLASS_MSG: &str = "Prefer `Time` over `DateTime`.";
const COERCION_MSG: &str = "Do not use `#to_datetime`.";

impl Cop for DateTime {
    fn name(&self) -> &'static str {
        "Style/DateTime"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if report_coercion(self, source, node, config, diagnostics) {
            return;
        }
        report_class(self, source, node, diagnostics, &mut corrections);
    }
}

fn report_coercion(
    cop: &DateTime,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    if call_method_name(source, node) != Some(b"to_datetime")
        || config.get_bool("AllowCoercion", false)
    {
        return false;
    }
    let (line, col) = source.offset_to_line_col(node.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, COERCION_MSG.to_string()));
    true
}

fn report_class(
    cop: &DateTime,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<crate::correction::Correction>>,
) {
    let Some(recv) = datetime_recv(source, node) else {
        return;
    };
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, CLASS_MSG.to_string());
    let name = datetime_name_node(recv);
    if push_replace(corrections, name.start_byte(), name.end_byte(), "Time", cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn datetime_name_node(recv: Node<'_>) -> Node<'_> {
    recv.child_by_field_name("name").unwrap_or(recv)
}

fn datetime_recv<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let recv = call_receiver(node)?;
    let ok = match recv.kind() {
        "constant" => is_const_named(source, recv, b"DateTime"),
        "scope_resolution" => recv
            .child_by_field_name("name")
            .is_some_and(|n| is_const_named(source, n, b"DateTime")),
        _ => false,
    };
    if !ok || historic_date(source, node) {
        return None;
    }
    Some(recv)
}

fn historic_date(source: &SourceFile, node: Node<'_>) -> bool {
    argument_nodes(node).iter().skip(1).any(|arg| {
        arg.kind() == "scope_resolution"
            && arg
                .child_by_field_name("scope")
                .is_some_and(|s| is_const_named(source, s, b"Date"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DateTime, "cops/style/date_time");
}